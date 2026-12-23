use candid::{encode_one, Principal};

use crate::{
    ledger::LedgerArgs,
    mgmt::upgrade_wasm,
    types::{
        ledger_suite::ledger::upgrade_args::UpgradeArgs,
        results::create_canister::CreateCanisterError,
    },
    wasm::ledger_wasm::get_stored_ledger_wasm,
};

pub async fn upgrade_ledger_canister(
    ledger_id: Principal,
    args: UpgradeArgs,
) -> Result<(), CreateCanisterError> {
    let ledger_wasm = get_stored_ledger_wasm();
    if ledger_wasm.is_empty() {
        return Err(CreateCanisterError::NoWasmStored);
    }

    let arg = encode_one(LedgerArgs::Upgrade(Some(args))).map_err(|e| {
        CreateCanisterError::InitArgsEncodingFailed(format!("Failed to encode upgrade args: {e}"))
    })?;

    upgrade_wasm(ledger_id, ledger_wasm, arg)
        .await
        .map_err(CreateCanisterError::WasmInstallationFailed)
}
