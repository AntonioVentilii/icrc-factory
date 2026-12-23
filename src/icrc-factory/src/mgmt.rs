use candid::Principal;
use ic_cdk::api::management_canister::{
    main::{
        create_canister, install_code, CanisterIdRecord, CanisterInstallMode, CanisterSettings,
        CreateCanisterArgument, InstallCodeArgument,
    },
    provisional::CanisterId,
};

pub async fn create_empty_canister(
    settings: CanisterSettings,
    cycles: u128,
) -> Result<Principal, String> {
    let args = CreateCanisterArgument {
        settings: Some(settings),
    };
    create_canister(args, cycles)
        .await
        .map(|(CanisterIdRecord { canister_id },)| canister_id)
        .map_err(|(code, msg)| format!("Failed to create canister: {code:?} - {msg}"))
}

pub async fn install_wasm(
    canister_id: Principal,
    wasm_module: Vec<u8>,
    arg: Vec<u8>,
) -> Result<(), String> {
    let args = InstallCodeArgument {
        mode: CanisterInstallMode::Install,
        canister_id,
        wasm_module,
        arg,
    };
    install_code(args)
        .await
        .map_err(|(code, msg)| format!("Failed to install code: {code:?} - {msg}"))
}

pub async fn upgrade_wasm(
    canister_id: CanisterId,
    wasm_module: Vec<u8>,
    arg: Vec<u8>,
) -> Result<(), String> {
    let args = InstallCodeArgument {
        mode: CanisterInstallMode::Upgrade(None),
        canister_id,
        wasm_module,
        arg,
    };
    install_code(args)
        .await
        .map_err(|(code, msg)| format!("Failed to upgrade code: {code:?} - {msg}"))
}
