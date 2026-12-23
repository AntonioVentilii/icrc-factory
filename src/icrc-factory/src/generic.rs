use candid::{encode_one, CandidType, Principal};
use ic_cdk::{api::management_canister::main::CanisterSettings, caller, id};

use crate::{
    index::create_default_index_init_args,
    ledger::create_default_ledger_init_args,
    methods::SignerMethods,
    mgmt::{create_canister_with_ic_mgmt, install_wasm},
    state::mutate_state,
    types::{
        args::create_canister::{CreateIcrcIndexArgs, CreateIcrcLedgerArgs},
        results::create_canister::{CreateCanisterError, CreateCanisterResult},
        stored_principal::StoredPrincipal,
        user_canister::{UserCanister, UserCanisterKind},
    },
    user_canister::upsert_user_canister,
    wasm::{index_wasm::get_stored_index_wasm, ledger_wasm::get_stored_ledger_wasm},
};

/// To create a canister, at least 500 billion cycles are needed to cover the base fee and
/// installation cost.
pub const MIN_CYCLES_FOR_CANISTER_CREATION: u64 = 500_000_000_000;

pub async fn create_icrc_ledger(args: CreateIcrcLedgerArgs) -> CreateCanisterResult {
    create_and_install(
        UserCanisterKind::IcrcLedger,
        SignerMethods::CreateIcrcLedger.fee(),
        get_stored_ledger_wasm(),
        create_default_ledger_init_args(args, caller()),
    )
    .await
    .into()
}

pub async fn create_icrc_index(args: CreateIcrcIndexArgs) -> CreateCanisterResult {
    create_and_install(
        UserCanisterKind::IcrcIndex,
        SignerMethods::CreateIcrcIndex.fee(),
        get_stored_index_wasm(),
        create_default_index_init_args(args.ledger_id),
    )
    .await
    .into()
}

async fn create_and_install(
    kind: UserCanisterKind,
    cycles: u64,
    wasm: Vec<u8>,
    init_args: impl CandidType,
) -> Result<Principal, CreateCanisterError> {
    if wasm.is_empty() {
        return Err(CreateCanisterError::NoWasmStored);
    }

    let caller = caller();
    let settings = CanisterSettings {
        controllers: Some(vec![id(), caller]),
        ..Default::default()
    };

    let canister_id = create_canister_with_ic_mgmt(Some(settings), cycles.into())
        .await
        .map_err(CreateCanisterError::CanisterCreationFailed)?;

    let mut canister = UserCanister {
        canister_id,
        kind,
        installed: false,
    };
    // Recorded before the installation, so that the caller still finds the canister if it fails.
    record_canister(caller, canister.clone());

    let arg = encode_one(init_args).map_err(|e| {
        CreateCanisterError::InitArgsEncodingFailed(format!("Failed to encode init args: {e}"))
    })?;

    install_wasm(canister_id, wasm, arg)
        .await
        .map_err(CreateCanisterError::WasmInstallationFailed)?;

    canister.installed = true;
    record_canister(caller, canister);

    Ok(canister_id)
}

fn record_canister(caller: Principal, canister: UserCanister) {
    mutate_state(|state| {
        upsert_user_canister(StoredPrincipal(caller), &mut state.user_canister, canister);
    });
}
