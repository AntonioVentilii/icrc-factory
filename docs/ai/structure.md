# Structure

One Cargo workspace ([`Cargo.toml`](../../Cargo.toml)) with one member, the canister crate
`src/icrc-factory` (`cdylib` for the wasm, `rlib` so the integration tests can import its types).

## Modules of `src/icrc-factory/src/`

| Module                  | Owns                                                                                                                                                                                                                                                                                                                  |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `lib.rs`                | Every canister endpoint (`#[init]`, `#[post_upgrade]`, `#[query]`, `#[update]`) and `export_candid!()`. Endpoints check payment, then call into the modules below.                                                                                                                                                    |
| `guards.rs`             | Endpoint guards: `caller_is_not_anonymous`, `caller_is_controller`.                                                                                                                                                                                                                                                   |
| `methods.rs`            | `SignerMethods`, the paid methods and their fee in cycles.                                                                                                                                                                                                                                                            |
| `state.rs`              | Stable memory: `MemoryId`s, the `State` struct, `read_state` / `mutate_state`, config access, `PAYMENT_GUARD`.                                                                                                                                                                                                        |
| `generic.rs`            | The flow that creates a ledger or an index: create the canister, record it, encode init args, install the wasm.                                                                                                                                                                                                       |
| `canister.rs`           | Upgrading a ledger the factory controls (`upgrade_ledger_canister`).                                                                                                                                                                                                                                                  |
| `ledger.rs`, `index.rs` | The `LedgerArgs` / `IndexArgs` variants sent to the ledger suite, and their default init args.                                                                                                                                                                                                                        |
| `mgmt.rs`               | Calls to the management canister: create, install, upgrade.                                                                                                                                                                                                                                                           |
| `user_canister.rs`      | The per-caller list of created canisters (`upsert_user_canister`).                                                                                                                                                                                                                                                    |
| `wasm/`                 | The stored ledger and index wasm (`ledger_wasm.rs`, `index_wasm.rs`) and fetching it over HTTPS outcalls (`utils.rs`).                                                                                                                                                                                                |
| `types/`                | Plain data types, no logic beyond conversions: endpoint `args/` and `results/`, `config.rs`, `memory.rs` (stable structure aliases), `candid.rs` (`Candid<T>` storable wrapper), `stored_principal.rs`, `user_canister.rs`, and `ledger_suite/` (mirrors of the ICRC ledger and index-ng init and upgrade arguments). |

## Where new code goes

- A new endpoint: its function in `lib.rs`, its argument and result types in `types/args/` and
  `types/results/`, its logic in the module that owns the concern (or a new module next to
  `generic.rs` and `canister.rs` for a new concern). See
  [`workflows/add-an-endpoint.md`](workflows/add-an-endpoint.md).
- A new paid method: a variant of `SignerMethods` in `methods.rs`.
- A new call to the management canister: `mgmt.rs`.
- New persisted data: a `MemoryId` and a field in `state.rs`, its alias in `types/memory.rs`. See
  [`workflows/add-stable-state.md`](workflows/add-stable-state.md).
- A new field of the ledger suite's arguments: the matching file under `types/ledger_suite/`, with
  the link to the upstream source it mirrors.
- A new test: `src/icrc-factory/tests/it/`, see [`testing.md`](testing.md).
- A new script: `scripts/`, named `<verb>.<topic>.sh` like the others, wired into `format.sh` or
  `lint.sh` when it is a format or lint step.

## Direction of dependencies

`lib.rs` depends on every module. The modules depend on `state` and on `types`; `types` depends
on nothing in the crate except other `types` and `ledger::LedgerArgs` (used by
`types/args/create_canister.rs`). `mgmt` and `wasm/utils` only wrap `ic_cdk` calls and depend on
no other module. A module imports what it needs from the module that owns it, not through the
crate root.
