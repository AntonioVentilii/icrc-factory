# Patterns

The patterns the canister really uses. Copy these; do not copy the anti-patterns at the end.

## Endpoints

- Every endpoint lives in `lib.rs`, with a doc comment. A public method documents the sections
  that apply to it (`# Access Control`, `# Arguments`, `# Returns`; `# Panics` for a trap), as in
  `create_icrc_ledger` ([`lib.rs:174`](../../src/icrc-factory/src/lib.rs#L174)).
- Access is checked with a guard in the attribute, never inside the body:
  `#[update(guard = "caller_is_not_anonymous")]` or `#[update(guard = "caller_is_controller")]`
  ([`lib.rs:195`](../../src/icrc-factory/src/lib.rs#L195), [`guards.rs`](../../src/icrc-factory/src/guards.rs)).
- The body stays thin and calls the module that owns the logic, as `set_ledger_wasm` calls
  `crate::wasm::ledger_wasm::set_ledger_wasm` ([`lib.rs:124`](../../src/icrc-factory/src/lib.rs#L124)).
- The Candid interface is generated: `export_candid!()` at the end of `lib.rs`, then `npm run did`.

## Payment

A paid endpoint deducts its fee with `PAYMENT_GUARD.deduct(payment.unwrap_or(PaymentType::AttachedCycles), SignerMethods::X.fee())`
before doing the work, and maps a payment error to `CreateCanisterError::PaymentError`
([`lib.rs:200`](../../src/icrc-factory/src/lib.rs#L200)). The fee of each paid method is a
variant of `SignerMethods` ([`methods.rs`](../../src/icrc-factory/src/methods.rs)); the payment
types accepted are listed once in `PAYMENT_GUARD` ([`state.rs:72`](../../src/icrc-factory/src/state.rs#L72)).

## Results and errors

- Endpoints return a named Candid variant with `Ok` and `Err`, never a generic `Result`
  (`scripts/lint.did.sh` rejects `Result` in the `.did`): `CreateCanisterResult`,
  `SetCanisterResult` ([`types/results/create_canister.rs`](../../src/icrc-factory/src/types/results/create_canister.rs)),
  `SetWasmResult` ([`types/results/set_wasm.rs`](../../src/icrc-factory/src/types/results/set_wasm.rs)).
- Internal functions return `Result<_, String>` and the endpoint layer maps the error into a
  variant of `CreateCanisterError` ([`canister.rs:25`](../../src/icrc-factory/src/canister.rs#L25)),
  or converts with `From` ([`types/results/set_wasm.rs:9`](../../src/icrc-factory/src/types/results/set_wasm.rs#L9)).
- Management canister errors become strings with their rejection code
  ([`mgmt.rs:18`](../../src/icrc-factory/src/mgmt.rs#L18)).
- `ic_cdk::trap` only where the call cannot go on: init with upgrade args
  ([`lib.rs:59`](../../src/icrc-factory/src/lib.rs#L59)), a full per-user list
  ([`user_canister.rs:22`](../../src/icrc-factory/src/user_canister.rs#L22)).

## State

- All state is in stable memory, read and written only through `read_state` and `mutate_state`
  ([`state.rs:43`](../../src/icrc-factory/src/state.rs#L43)). Nothing lives in plain heap
  globals except `PAYMENT_GUARD`, which is rebuilt from the config.
- Each stable structure has its own `MemoryId` constant in `state.rs` and a type alias in
  [`types/memory.rs`](../../src/icrc-factory/src/types/memory.rs).
- Values that are not fixed size are stored as `Candid<T>`
  ([`types/candid.rs`](../../src/icrc-factory/src/types/candid.rs)); map keys that are principals
  are `StoredPrincipal` ([`types/stored_principal.rs`](../../src/icrc-factory/src/types/stored_principal.rs)).
- The config is set at init or by an upgrade with `Args::Init`, and read with `read_config`
  ([`state.rs:55`](../../src/icrc-factory/src/state.rs#L55)).

## Ledger suite arguments

The ledger and index argument types are mirrored by hand from the `dfinity/ic` sources, each with a
doc link to the exact commit and line it mirrors
([`types/ledger_suite/ledger/init_args.rs:31`](../../src/icrc-factory/src/types/ledger_suite/ledger/init_args.rs#L31)).
That commit matches the wasm URLs in [`package.json`](../../package.json); keep the two together
(see [`workflows/bump-ledger-suite.md`](workflows/bump-ledger-suite.md)).

## Created canisters

A created canister is recorded for its caller before installation with `installed: false` and
again after with `installed: true`, through `upsert_user_canister`
([`generic.rs:52`](../../src/icrc-factory/src/generic.rs#L52),
[`user_canister.rs:8`](../../src/icrc-factory/src/user_canister.rs#L8)).

## Anti-patterns found in the code

Named so nobody copies them. Each is cleanup work for its own pull request.

1. **Copy-paste flows.** `create_icrc_ledger` and `create_icrc_index` in `generic.rs` repeat the
   same settings, recording and encoding steps; `set_index_canister`, `set_symbol` and `set_name`
   in `lib.rs` share one body; `install_wasm` and `upgrade_wasm` in `mgmt.rs` differ only by the
   install mode; `wasm/ledger_wasm.rs` and `wasm/index_wasm.rs` mirror each other (rule 9).
2. **Magic values outside an owner** (rule 5): the default symbol, name, fee and decimals in
   `generic.rs`, the archive options in `ledger.rs`, the page size `50` in
   `list_all_canisters_paginated`, the response size and outcall cycles in `wasm/utils.rs`.
3. **`expect` outside tests** (rule 6): `read_config` and `post_upgrade` (`state.rs`, `lib.rs`),
   the `Storable` impls in `types/candid.rs` and `types/stored_principal.rs`.
4. **Imports through the crate root.** `canister.rs` takes `get_stored_ledger_wasm`,
   `upgrade_wasm` and the result types from `lib.rs`'s `use` list instead of their owners.
5. **Wrong or unused names.** `icrc_index_wasm` is typed `IcrcLedgerWasmCell` in `state.rs`
   while `IcrcIndexWasmCell` is unused; `SignerMethods` names fees of a factory, not a signer;
   `MIN_CYCLES_FOR_CANISTER_CREATION` lives in `generic.rs` but only `methods.rs` uses it.
6. **Suppressed lints** (rule 6): `#[allow(clippy::match_same_arms)]` in `methods.rs`, and
   `#[allow(dead_code)]` on test helpers instead of removing what is unused.
7. **Comments that say what** (rule 14): the inline comments in `wasm/utils.rs`.
8. **Hand-rolled pagination.** `list_all_canisters_paginated` counts and skips in nested loops
   where an iterator with `skip` and `take` says it once (rule 16).
