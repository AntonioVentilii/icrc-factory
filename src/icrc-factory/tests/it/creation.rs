use candid::{CandidType, Nat, Principal};
use icrc_factory::types::{
    args::create_canister::{CreateIcrcIndexArgs, CreateIcrcLedgerArgs},
    user_canister::{UserCanister, UserCanisterKind},
};
use icrc_ledger_types::icrc1::account::Account;
use serde::de::DeserializeOwned;

use crate::utils::{
    ledger_suite::{create, setup_with_payer, PicCanister},
    pocketic::{caller, controller, PicBackend, PicCanisterTrait},
};

const DEFAULT_LEDGER: CreateIcrcLedgerArgs = CreateIcrcLedgerArgs {
    symbol: None,
    name: None,
    transfer_fee: None,
    decimals: None,
    minting_account: None,
};

fn user_canisters(factory: &PicBackend, caller: Principal) -> Vec<UserCanister> {
    factory
        .query(caller, "list_user_canisters", ())
        .expect("Failed to list the caller's canisters")
}

fn token(ledger: &PicCanister) -> (String, String, u8, Nat, Option<Account>) {
    fn get<T: DeserializeOwned + CandidType>(ledger: &PicCanister, method: &str) -> T {
        ledger
            .query(Principal::anonymous(), method, ())
            .unwrap_or_else(|e| panic!("Failed to query {method}: {e}"))
    }

    (
        get(ledger, "icrc1_symbol"),
        get(ledger, "icrc1_name"),
        get(ledger, "icrc1_decimals"),
        get(ledger, "icrc1_fee"),
        get(ledger, "icrc1_minting_account"),
    )
}

#[test]
fn test_create_ledger_without_args_uses_the_defaults() {
    let (factory, payment) = setup_with_payer(caller());

    let ledger = create(
        &factory,
        caller(),
        "create_icrc_ledger",
        DEFAULT_LEDGER,
        payment,
    );

    assert_eq!(
        token(&ledger),
        (
            "TKN".to_string(),
            "ICRC Token".to_string(),
            8,
            Nat::from(10_000u64),
            Some(caller().into())
        )
    );
}

#[test]
fn test_create_ledger_with_args_uses_them() {
    let (factory, payment) = setup_with_payer(caller());

    let args = CreateIcrcLedgerArgs {
        symbol: Some("ABC".to_string()),
        name: Some("Alphabet".to_string()),
        transfer_fee: Some(5),
        decimals: Some(2),
        minting_account: Some(controller().into()),
    };
    let ledger = create(&factory, caller(), "create_icrc_ledger", args, payment);

    assert_eq!(
        token(&ledger),
        (
            "ABC".to_string(),
            "Alphabet".to_string(),
            2,
            Nat::from(5u64),
            Some(controller().into())
        )
    );
}

#[test]
fn test_created_canisters_are_installed_and_listed_for_their_creator() {
    let (factory, payment) = setup_with_payer(caller());

    let ledger = create(
        &factory,
        caller(),
        "create_icrc_ledger",
        DEFAULT_LEDGER,
        payment.clone(),
    );
    let ledger_id = ledger.canister_id();
    let index = create(
        &factory,
        caller(),
        "create_icrc_index",
        CreateIcrcIndexArgs { ledger_id },
        payment,
    );

    let indexed: Principal = index
        .query(Principal::anonymous(), "ledger_id", ())
        .expect("Failed to query the index");
    assert_eq!(indexed, ledger_id);

    assert_eq!(
        user_canisters(&factory, caller()),
        [
            (ledger_id, UserCanisterKind::IcrcLedger),
            (index.canister_id(), UserCanisterKind::IcrcIndex),
        ]
        .map(|(canister_id, kind)| UserCanister {
            canister_id,
            kind,
            installed: true,
        })
    );
    assert_eq!(user_canisters(&factory, controller()), []);

    for canister in [ledger_id, index.canister_id()] {
        let mut controllers = factory.pic().get_controllers(canister);
        controllers.sort();
        let mut expected = vec![factory.canister_id(), caller()];
        expected.sort();
        assert_eq!(controllers, expected);
    }
}
