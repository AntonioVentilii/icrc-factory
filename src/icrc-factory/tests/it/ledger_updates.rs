use candid::Principal;
use icrc_factory::types::{
    args::create_canister::{SetIndexCanisterArgs, SetNameArgs, SetSymbolArgs},
    results::create_canister::{CreateCanisterError, SetCanisterResult},
};

use crate::utils::{
    ledger::setup_with_ledger,
    mock::USER_1,
    pocketic::{caller, controller, PicBackend, PicCanisterTrait},
};

/// Calls every endpoint that updates `ledger_id`, and returns their results by method name.
fn update_ledger(
    factory: &PicBackend,
    caller: Principal,
    ledger_id: Principal,
) -> [(&'static str, Result<SetCanisterResult, String>); 3] {
    [
        (
            "set_symbol",
            factory.update(
                caller,
                "set_symbol",
                SetSymbolArgs {
                    ledger_id,
                    symbol: "NEW".to_string(),
                },
            ),
        ),
        (
            "set_name",
            factory.update(
                caller,
                "set_name",
                SetNameArgs {
                    ledger_id,
                    name: "New Name".to_string(),
                },
            ),
        ),
        (
            "set_index_canister",
            factory.update(
                caller,
                "set_index_canister",
                SetIndexCanisterArgs {
                    ledger_id,
                    index_id: factory.canister_id,
                },
            ),
        ),
    ]
}

#[test]
fn test_ledger_updates_by_owner_succeed() {
    let (factory, ledger) = setup_with_ledger(caller());

    for (method, result) in update_ledger(&factory, caller(), ledger.canister_id()) {
        assert_eq!(result, Ok(SetCanisterResult::Ok()), "{method}");
    }

    assert_eq!(ledger.text_metadata("icrc1:symbol"), "NEW");
    assert_eq!(ledger.text_metadata("icrc1:name"), "New Name");
    assert_eq!(
        ledger.text_metadata("icrc106:index_principal"),
        factory.canister_id.to_text()
    );
}

#[test]
fn test_ledger_updates_by_others_leave_the_ledger_unchanged() {
    let (factory, ledger) = setup_with_ledger(caller());
    let before = ledger.metadata();
    let other_user = Principal::from_text(USER_1).expect("Failed to parse the user principal");

    for other in [other_user, controller()] {
        for (method, result) in update_ledger(&factory, other, ledger.canister_id()) {
            assert_eq!(
                result,
                Ok(SetCanisterResult::Err(CreateCanisterError::NotLedgerOwner)),
                "{method}"
            );
        }
    }

    assert_eq!(ledger.metadata(), before);
}

#[test]
fn test_ledger_updates_by_anonymous_leave_the_ledger_unchanged() {
    let (factory, ledger) = setup_with_ledger(caller());
    let before = ledger.metadata();

    for (method, result) in update_ledger(&factory, Principal::anonymous(), ledger.canister_id()) {
        assert!(result.is_err(), "{method}: {result:?}");
    }

    assert_eq!(ledger.metadata(), before);
}
