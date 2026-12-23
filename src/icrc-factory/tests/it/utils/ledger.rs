//! A factory that can create ledgers, and access to the ledgers it creates.
use std::{fs::read, sync::Arc};

use candid::{encode_args, encode_one, CandidType, Nat, Principal};
use ic_papi_api::{caller::CallerPaysIcrc2Tokens, PaymentType};
use icrc_factory::types::{
    args::create_canister::CreateIcrcLedgerArgs,
    config::InitArgs as FactoryInitArgs,
    ledger_suite::{
        common::FeatureFlags,
        ledger::init_args::{ArchiveOptions, InitArgs},
    },
    results::create_canister::CreateCanisterResult,
};
use icrc_ledger_types::{
    icrc::generic_metadata_value::MetadataValue,
    icrc1::account::Account,
    icrc2::approve::{ApproveArgs, ApproveError},
};
use pocket_ic::PocketIc;

use super::pocketic::{controller, create_canister, BackendBuilder, PicBackend, PicCanisterTrait};

const LEDGER_WASM: &str = "../../target/ic/ic-icrc1-ledger.wasm.gz";
const FACTORY_CYCLES: u128 = 100_000_000_000_000;
const PAYER_BALANCE: u64 = 10_000_000_000_000;

#[derive(CandidType)]
enum LedgerArg {
    Init(InitArgs),
}

/// A canister on the same `PocketIC` instance as the factory.
pub struct PicLedger {
    pic: Arc<PocketIc>,
    canister_id: Principal,
}

impl PicCanisterTrait for PicLedger {
    fn pic(&self) -> Arc<PocketIc> {
        self.pic.clone()
    }

    fn canister_id(&self) -> Principal {
        self.canister_id
    }
}

impl PicLedger {
    pub fn metadata(&self) -> Vec<(String, MetadataValue)> {
        self.query(Principal::anonymous(), "icrc1_metadata", ())
            .expect("Failed to query the ledger metadata")
    }

    pub fn text_metadata(&self, key: &str) -> String {
        match self.metadata().into_iter().find(|(k, _)| k == key) {
            Some((_, MetadataValue::Text(value))) => value,
            other => panic!("Expected a text metadata entry for {key}, got {other:?}"),
        }
    }
}

fn ledger_wasm() -> Vec<u8> {
    read(LEDGER_WASM)
        .unwrap_or_else(|_| panic!("Could not find {LEDGER_WASM}: run scripts/test-rust.sh"))
}

fn install_payment_ledger(pic: &PocketIc, payer: Principal) -> Principal {
    let ledger_id = create_canister(pic);
    pic.add_cycles(ledger_id, FACTORY_CYCLES);

    let arg = LedgerArg::Init(InitArgs {
        minting_account: controller().into(),
        fee_collector_account: None,
        initial_balances: vec![(payer.into(), Nat::from(PAYER_BALANCE))],
        transfer_fee: Nat::from(0u8),
        decimals: None,
        token_name: "Payment".to_string(),
        token_symbol: "PAY".to_string(),
        metadata: vec![],
        archive_options: ArchiveOptions {
            trigger_threshold: 2_000,
            num_blocks_to_archive: 1_000,
            node_max_memory_size_bytes: None,
            max_message_size_bytes: None,
            controller_id: controller(),
            more_controller_ids: None,
            cycles_for_archive_creation: None,
            max_transactions_per_response: None,
        },
        max_memo_length: None,
        feature_flags: Some(FeatureFlags { icrc2: true }),
        index_principal: None,
    });
    pic.install_canister(
        ledger_id,
        ledger_wasm(),
        encode_one(arg).expect("encode ledger args"),
        None,
    );
    ledger_id
}

/// Deploys the factory and has `owner` create a ledger with it, paid in ICRC-2 tokens because an
/// ingress message cannot attach cycles.
pub fn setup_with_ledger(owner: Principal) -> (PicBackend, PicLedger) {
    let builder = BackendBuilder::default();
    let pic = Arc::new(builder.start_pic());
    let payment_ledger = PicLedger {
        pic: pic.clone(),
        canister_id: install_payment_ledger(&pic, owner),
    };

    let factory = PicBackend {
        canister_id: builder
            .with_init_args(FactoryInitArgs {
                cycles_ledger: Some(payment_ledger.canister_id),
            })
            .deploy_to(&pic),
        pic: pic.clone(),
    };
    pic.add_cycles(factory.canister_id, FACTORY_CYCLES);

    factory
        .update::<()>(controller(), "set_ledger_wasm", ledger_wasm())
        .expect("Failed to store the ledger wasm");

    payment_ledger
        .update::<Result<Nat, ApproveError>>(
            owner,
            "icrc2_approve",
            ApproveArgs {
                from_subaccount: None,
                spender: Account::from(factory.canister_id),
                amount: Nat::from(PAYER_BALANCE),
                expected_allowance: None,
                expires_at: None,
                fee: None,
                memo: None,
                created_at_time: None,
            },
        )
        .expect("Failed to call icrc2_approve")
        .expect("Failed to approve the factory");

    let args = CreateIcrcLedgerArgs {
        symbol: None,
        name: None,
        transfer_fee: None,
        decimals: None,
        minting_account: None,
    };
    let payment = Some(PaymentType::CallerPaysIcrc2Tokens(CallerPaysIcrc2Tokens {
        ledger: payment_ledger.canister_id,
    }));
    let created: CreateCanisterResult = factory
        .update_raw(
            owner,
            "create_icrc_ledger",
            encode_args((args, payment)).expect("encode create_icrc_ledger args"),
        )
        .expect("Failed to call create_icrc_ledger");

    match created {
        CreateCanisterResult::Ok(canister_id) => (factory, PicLedger { pic, canister_id }),
        CreateCanisterResult::Err(err) => panic!("Failed to create a ledger: {err:?}"),
    }
}
