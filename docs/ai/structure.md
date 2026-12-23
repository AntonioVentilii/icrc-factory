# Structure

One Cargo workspace ([`Cargo.toml`](../../Cargo.toml)) with one member, the canister crate
`src/icrc-factory` (`cdylib` for the wasm, `rlib` so the integration tests can import its types).

## Modules of `src/icrc-factory/src/`

| Module                  | Owns                                                                                                                                                                                                                                                                                                                 |
| ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `lib.rs`                | Every canister endpoint (`#[init]`, `#[post_upgrade]`, `#[query]`, `#[update]`) and `export_candid!()`. Endpoints check payment, then call into the modules below.                                                                                                                                                   |
| `guards.rs`             | Endpoint guards: `caller_is_not_anonymous`, `caller_is_controller`.                                                                                                                                                                                                                                                  |
| `methods.rs`            | `PaidMethod`, the paid methods and their fee in cycles.                                                                                                                                                                                                                                                              |
| `state.rs`              | Stable memory: `MemoryId`s, the `State` struct, `read_state` / `mutate_state`, config access, `PAYMENT_GUARD`.                                                                                                                                                                                                       |
| `create.rs`             | `create_and_install`, the flow that creates a ledger or an index: create the canister, record it, encode init args, install the wasm.                                                                                                                                                                                |
| `upgrade.rs`            | Upgrading a ledger the factory controls (`upgrade_ledger_canister`).                                                                                                                                                                                                                                                 |
| `ledger.rs`, `index.rs` | The default init arguments of a new ledger and a new index.                                                                                                                                                                                                                                                          |
| `mgmt.rs`               | Calls to the management canister: create, install, upgrade.                                                                                                                                                                                                                                                          |
| `user_canisters.rs`     | The list of created canisters per caller: adding to it (`upsert_user_canister`) and paging through it (`canisters_page`).                                                                                                                                                                                            |
| `wasm/`                 | The stored ledger and index wasm (`ledger_wasm.rs`, `index_wasm.rs`) and fetching it over HTTPS outcalls (`utils.rs`).                                                                                                                                                                                               |
| `types/`                | Plain data types, no logic beyond conversions: endpoint `args/` and `results/`, `config.rs`, `memory.rs` (stable structure aliases), `candid.rs` (`Candid<T>` storable wrapper), `stored_principal.rs`, `user_canister.rs`, and `ledger_suite/` (mirrors of the arguments that the ICRC ledger and index-ng accept). |

## Where new code goes

- A new endpoint: its function in `lib.rs`, its argument and result types in `types/args/` and
  `types/results/`, its logic in the module that owns the concern (or a new module next to
  `create.rs` and `upgrade.rs` for a new concern). See
  [`workflows/add-an-endpoint.md`](workflows/add-an-endpoint.md).
- A new paid method: a variant of `PaidMethod` in `methods.rs`.
- A new call to the management canister: `mgmt.rs`.
- New persisted data: a `MemoryId` and a field in `state.rs`, its alias in `types/memory.rs`. See
  [`workflows/add-stable-state.md`](workflows/add-stable-state.md).
- A new field of the ledger suite's arguments: the matching file under `types/ledger_suite/`, with
  the link to the upstream source it mirrors.
- A new test: `src/icrc-factory/tests/it/`, see [`testing.md`](testing.md).
- A new script: `scripts/`, starting from the repository root like the others. A format or lint step is named
  `format.<topic>.sh` or `lint.<topic>.sh`, and `format.sh` or `lint.sh` runs it.

## Direction of dependencies

Each layer depends only on the ones below it:

1. `lib.rs`, the endpoints.
2. `create` and `upgrade`, the flows, and `guards`.
3. `ledger`, `index`, `methods`, `user_canisters`, `wasm` and `mgmt`, the pieces the flows put
   together. `mgmt` and `wasm/utils` only wrap `ic_cdk` calls.
4. `state`.
5. `types`, which depends on nothing else in the crate.

A module imports what it needs from the module that owns it, not through the crate root.
