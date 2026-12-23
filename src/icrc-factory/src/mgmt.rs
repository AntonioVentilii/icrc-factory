use ic_cdk::api::management_canister::{
    main::{
        create_canister, install_code, CanisterIdRecord, CanisterInstallMode, CanisterSettings,
        CreateCanisterArgument, InstallCodeArgument,
    },
    provisional::CanisterId,
};

pub async fn create_canister_with_ic_mgmt(
    settings: Option<CanisterSettings>,
    cycles: u128,
) -> Result<CanisterId, String> {
    create_canister(CreateCanisterArgument { settings }, cycles)
        .await
        .map(|(CanisterIdRecord { canister_id },)| canister_id)
        .map_err(|(code, msg)| format!("Failed to create canister: {code:?} - {msg}"))
}

pub async fn install_wasm(
    canister_id: CanisterId,
    wasm_module: Vec<u8>,
    arg: Vec<u8>,
) -> Result<(), String> {
    run_install_code(CanisterInstallMode::Install, canister_id, wasm_module, arg)
        .await
        .map_err(|e| format!("Failed to install code: {e}"))
}

pub async fn upgrade_wasm(
    canister_id: CanisterId,
    wasm_module: Vec<u8>,
    arg: Vec<u8>,
) -> Result<(), String> {
    run_install_code(
        CanisterInstallMode::Upgrade(None),
        canister_id,
        wasm_module,
        arg,
    )
    .await
    .map_err(|e| format!("Failed to upgrade code: {e}"))
}

async fn run_install_code(
    mode: CanisterInstallMode,
    canister_id: CanisterId,
    wasm_module: Vec<u8>,
    arg: Vec<u8>,
) -> Result<(), String> {
    install_code(InstallCodeArgument {
        mode,
        canister_id,
        wasm_module,
        arg,
    })
    .await
    .map_err(|(code, msg)| format!("{code:?} - {msg}"))
}
