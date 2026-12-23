use candid::{encode_one, Principal};
use icrc_factory::types::config::{Args, Config, InitArgs};

use crate::utils::{
    pic_canister::PicCanister,
    pocketic::{caller, controller, cycles_ledger_canister_id, setup, BackendBuilder},
};

/// Checks that every user but the anonymous one reads this payment ledger from `config`.
fn assert_config(factory: &PicCanister, cycles_ledger: Principal) {
    for user in [controller(), caller()] {
        assert_eq!(
            factory.query(user, "config", ()),
            Ok(Config { cycles_ledger }),
            "{user}"
        );
    }

    let anonymous: Result<Config, String> = factory.query(Principal::anonymous(), "config", ());
    assert!(anonymous.is_err(), "{anonymous:?}");
}

#[test]
fn test_init_stores_the_config() {
    assert_config(&setup(), cycles_ledger_canister_id());
}

#[test]
fn test_init_with_upgrade_args_traps() {
    let result = std::panic::catch_unwind(|| {
        let bad_arg = encode_one(Args::Upgrade).expect("encode upgrade args");

        BackendBuilder::default().with_arg(bad_arg).deploy();
    });

    assert!(result.is_err());
}

#[test]
fn test_upgrade_without_init_args_keeps_the_config() {
    for arg in [None, Some(Args::Upgrade)] {
        let factory = setup();

        factory
            .upgrade_latest_wasm(encode_one(arg).expect("encode upgrade args"))
            .expect("Failed to upgrade");

        assert_config(&factory, cycles_ledger_canister_id());
    }
}

#[test]
fn test_upgrade_with_init_args_updates_the_config() {
    let factory = setup();
    let new_ledger = Principal::management_canister();
    let init_args = Args::Init(InitArgs {
        cycles_ledger: Some(new_ledger),
    });

    factory
        .upgrade_latest_wasm(encode_one(Some(init_args)).expect("encode init args"))
        .expect("Failed to upgrade");

    assert_config(&factory, new_ledger);
}
