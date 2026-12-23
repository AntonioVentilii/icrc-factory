# Patterns

The patterns the canister really uses. Copy these; do not copy the anti-patterns at the end.

## Endpoints

- Every endpoint lives in `lib.rs`, with a doc comment. A public method documents the sections
  that apply to it (`# Access Control`, `# Arguments`, `# Returns`; `# Panics` for a trap), as in
  `create_icrc_ledger` ([`lib.rs`](../../src/icrc-factory/src/lib.rs)).
- Access is checked with a guard in the attribute, never inside the body:
  `#[update(guard = "caller_is_not_anonymous")]` or `#[update(guard = "caller_is_controller")]`
  ([`lib.rs`](../../src/icrc-factory/src/lib.rs), [`guards.rs`](../../src/icrc-factory/src/guards.rs)).
- The body stays thin and calls the module that owns the logic, as `set_ledger_wasm` calls
  `crate::wasm::ledger_wasm::set_ledger_wasm` ([`lib.rs`](../../src/icrc-factory/src/lib.rs)).
- The Candid interface is generated: `export_candid!()` at the end of `lib.rs`, then `npm run did`.

## Payment

A paid endpoint deducts its fee with `PAYMENT_GUARD.deduct(payment.unwrap_or(PaymentType::AttachedCycles), PaidMethod::X.fee())`
before doing the work, and maps a payment error to `CreateCanisterError::PaymentError`
([`lib.rs`](../../src/icrc-factory/src/lib.rs)). The fee of each paid method is a
variant of `PaidMethod` ([`methods.rs`](../../src/icrc-factory/src/methods.rs)); the payment
types accepted are listed once in `PAYMENT_GUARD` ([`state.rs`](../../src/icrc-factory/src/state.rs)).

## Results and errors

- Endpoints return a named Candid variant with `Ok` and `Err`, never a generic `Result`
  (`scripts/lint.did.sh` rejects `Result` in the `.did`): `CreateCanisterResult`,
  `SetCanisterResult` ([`types/results/create_canister.rs`](../../src/icrc-factory/src/types/results/create_canister.rs)),
  `SetWasmResult` ([`types/results/set_wasm.rs`](../../src/icrc-factory/src/types/results/set_wasm.rs)).
- Internal functions return a `Result` and use `?`. The flows in
  [`create.rs`](../../src/icrc-factory/src/create.rs) and
  [`upgrade.rs`](../../src/icrc-factory/src/upgrade.rs) return `Result<_, CreateCanisterError>`,
  and the calls they make return `Result<_, String>`, mapped into the variant that says what failed.
  Each result variant converts from its `Result` with `From`.
- Management canister errors become strings with their rejection code
  ([`mgmt.rs`](../../src/icrc-factory/src/mgmt.rs)).
- `ic_cdk::trap` only where the call cannot go on, with a message that says why: init with upgrade
  arguments ([`lib.rs`](../../src/icrc-factory/src/lib.rs)), a missing config
  ([`state.rs`](../../src/icrc-factory/src/state.rs)), a stored value that does not
  encode or decode
  ([`types/candid.rs`](../../src/icrc-factory/src/types/candid.rs)), a full per-user list
  ([`user_canisters.rs`](../../src/icrc-factory/src/user_canisters.rs)). `expect` and `unwrap` are for
  tests.

## State

- All state is in stable memory, read and written only through `read_state` and `mutate_state`
  ([`state.rs`](../../src/icrc-factory/src/state.rs)). Nothing lives in plain heap
  globals except `PAYMENT_GUARD`, which is rebuilt from the config.
- Each stable structure has its own `MemoryId` constant in `state.rs` and a type alias in
  [`types/memory.rs`](../../src/icrc-factory/src/types/memory.rs).
- The stored wasms are plain `Vec<u8>`. Other values are stored as `Candid<T>`
  ([`types/candid.rs`](../../src/icrc-factory/src/types/candid.rs)); map keys that are principals
  are `StoredPrincipal` ([`types/stored_principal.rs`](../../src/icrc-factory/src/types/stored_principal.rs)).
- The config is set at init or by an upgrade with `Args::Init`, and read with `read_config`
  ([`state.rs`](../../src/icrc-factory/src/state.rs)).

## Ledger suite arguments

The ledger and index argument types are mirrored by hand from the `dfinity/ic` sources, each with a
doc link to the exact commit and line it mirrors
([`types/ledger_suite/ledger/init_args.rs`](../../src/icrc-factory/src/types/ledger_suite/ledger/init_args.rs)).
That commit is the one `scripts/set-wasm.sh` loads; keep the two together
(see [`workflows/bump-ledger-suite.md`](workflows/bump-ledger-suite.md)).

## Created canisters

A created canister is recorded for its caller before installation with `installed: false` and
again after with `installed: true`, through `upsert_user_canister`
([`create.rs`](../../src/icrc-factory/src/create.rs),
[`user_canisters.rs`](../../src/icrc-factory/src/user_canisters.rs)).

## Anti-patterns

Found in the code once and removed. Do not bring them back.

1. **A flow copied per canister kind** (rule 9). `create_and_install` in `create.rs` holds the
   creation flow, `upgrade_ledger_canister` the upgrade; an endpoint passes only what differs.
2. **A value written where it is used** (rule 5). Defaults, limits and fees are constants of the module
   that owns them: `ledger.rs`, `wasm/utils.rs`, `methods.rs`.
3. **Imports through the crate root.** A module imports from the module that owns the item, not from
   what `lib.rs` happens to `use`.
4. **A silenced lint** (rule 6). `scripts/lint.suppressions.sh` refuses `#[allow]` in the canister.
