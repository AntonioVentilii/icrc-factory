//! A factory that can create ledgers and indexes, and access to the canisters it creates.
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
    icrc1::account::Account,
    icrc2::approve::{ApproveArgs, ApproveError},
};
use pocket_ic::PocketIc;

use super::pocketic::{controller, create_canister, BackendBuilder, PicBackend, PicCanisterTrait};

pub const LEDGER_WASM: &str = "../../target/ic/ic-icrc1-ledger.wasm.gz";
pub const INDEX_WASM: &str = "../../target/ic/ic-icrc1-index-ng.wasm.gz";
const FACTORY_CYCLES: u128 = 100_000_000_000_000;
const PAYER_BALANCE: u64 = 10_000_000_000_000;

pub const DEFAULT_LEDGER: CreateIcrcLedgerArgs = CreateIcrcLedgerArgs {
    symbol: None,
    name: None,
    transfer_fee: None,
    decimals: None,
    minting_account: None,
};

#[derive(CandidType)]
enum LedgerArg {
    Init(InitArgs),
}

/// A canister on the same `PocketIC` instance as the factory.
pub struct PicCanister {
    pic: Arc<PocketIc>,
    canister_id: Principal,
}

impl PicCanisterTrait for PicCanister {
    fn pic(&self) -> Arc<PocketIc> {
        self.pic.clone()
    }

    fn canister_id(&self) -> Principal {
        self.canister_id
    }
}

pub fn wasm(path: &str) -> Vec<u8> {
    read(path).unwrap_or_else(|_| panic!("Could not find {path}: run scripts/test-rust.sh"))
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
        wasm(LEDGER_WASM),
        encode_one(arg).expect("encode ledger args"),
        None,
    );
    ledger_id
}

/// Deploys the factory with both wasms stored, and lets `payer` pay it in ICRC-2 tokens because an
/// ingress message cannot attach cycles. Returns the factory and the payment to pass to it.
pub fn setup_with_payer(payer: Principal) -> (PicBackend, PaymentType) {
    let builder = BackendBuilder::default();
    let pic = Arc::new(builder.start_pic());
    let payment_ledger = PicCanister {
        pic: pic.clone(),
        canister_id: install_payment_ledger(&pic, payer),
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

    for (method, path) in [
        ("set_ledger_wasm", LEDGER_WASM),
        ("set_index_wasm", INDEX_WASM),
    ] {
        factory
            .update::<()>(controller(), method, wasm(path))
            .unwrap_or_else(|e| panic!("Failed to call {method}: {e}"));
    }

    payment_ledger
        .update::<Result<Nat, ApproveError>>(
            payer,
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

    let payment = PaymentType::CallerPaysIcrc2Tokens(CallerPaysIcrc2Tokens {
        ledger: payment_ledger.canister_id,
    });
    (factory, payment)
}

/// Calls a creation endpoint, and returns the new canister.
pub fn create(
    factory: &PicBackend,
    caller: Principal,
    method: &str,
    args: impl CandidType,
    payment: PaymentType,
) -> PicCanister {
    let result: CreateCanisterResult = factory
        .update_raw(
            caller,
            method,
            encode_args((args, Some(payment))).expect("encode creation args"),
        )
        .unwrap_or_else(|e| panic!("Failed to call {method}: {e}"));

    match result {
        CreateCanisterResult::Ok(canister_id) => PicCanister {
            pic: factory.pic(),
            canister_id,
        },
        CreateCanisterResult::Err(err) => panic!("{method} failed: {err:?}"),
    }
}
