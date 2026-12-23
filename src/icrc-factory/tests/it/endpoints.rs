use candid::{decode_one, encode_args, encode_one, Principal};
use icrc_factory::types::{
    args::create_canister::CreateIcrcIndexArgs,
    config::Args,
    results::create_canister::{CreateCanisterError, CreateCanisterResult},
    user_canister::UserCanister,
};

use crate::utils::{
    ledger_suite::{create, setup_with_payer, DEFAULT_LEDGER},
    pocketic::{caller, controller, setup, PicBackend, PicCanisterTrait},
};

fn all_canisters(
    factory: &PicBackend,
    offset: Option<u64>,
    limit: Option<u64>,
) -> Vec<UserCanister> {
    let reply = factory
        .pic
        .query_call(
            factory.canister_id,
            Principal::anonymous(),
            "list_all_canisters_paginated",
            encode_args((offset, limit)).expect("encode the page"),
        )
        .expect("Failed to list all the canisters");
    decode_one(&reply).expect("decode the page")
}

#[test]
fn test_storing_a_wasm_is_for_controllers_only() {
    let factory = setup();

    for method in ["set_ledger_wasm", "set_index_wasm"] {
        for user in [caller(), Principal::anonymous()] {
            let result = factory.update::<()>(user, method, b"wasm".to_vec());
            assert!(result.is_err(), "{method}: {result:?}");
        }
        assert_eq!(
            factory.update(controller(), method, b"wasm".to_vec()),
            Ok(()),
            "{method}"
        );
    }
}

#[test]
fn test_creating_a_canister_without_paying_is_refused() {
    let (factory, _) = setup_with_payer(caller());
    let index_args = CreateIcrcIndexArgs {
        ledger_id: controller(),
    };

    for (method, args) in [
        ("create_icrc_ledger", encode_one(DEFAULT_LEDGER)),
        ("create_icrc_index", encode_one(index_args)),
    ] {
        let result: CreateCanisterResult = factory
            .update_raw(caller(), method, args.expect("encode creation args"))
            .unwrap_or_else(|e| panic!("Failed to call {method}: {e}"));
        assert!(
            matches!(
                result,
                CreateCanisterResult::Err(CreateCanisterError::PaymentError(_))
            ),
            "{method}: {result:?}"
        );
    }

    assert_eq!(all_canisters(&factory, None, None), []);
}

#[test]
fn test_created_canisters_are_listed_in_pages_and_survive_an_upgrade() {
    let (factory, payment) = setup_with_payer(caller());
    let ledger = create(
        &factory,
        caller(),
        "create_icrc_ledger",
        DEFAULT_LEDGER,
        payment.clone(),
    );
    let index_args = CreateIcrcIndexArgs {
        ledger_id: ledger.canister_id(),
    };
    let index = create(&factory, caller(), "create_icrc_index", index_args, payment);

    let ids = |offset, limit| -> Vec<Principal> {
        all_canisters(&factory, offset, limit)
            .iter()
            .map(|canister| canister.canister_id)
            .collect()
    };
    assert_eq!(ids(None, None), [ledger.canister_id(), index.canister_id()]);
    assert_eq!(ids(Some(1), None), [index.canister_id()]);
    assert_eq!(ids(None, Some(1)), [ledger.canister_id()]);

    let before = all_canisters(&factory, None, None);
    factory
        .upgrade_latest_wasm(Some(
            encode_one(Args::Upgrade).expect("encode upgrade args"),
        ))
        .expect("Failed to upgrade");
    assert_eq!(all_canisters(&factory, None, None), before);
}
