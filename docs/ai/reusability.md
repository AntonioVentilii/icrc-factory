# Reusability catalog

Search here before writing a helper, a type or a constant (rule 4). Add what you create that others
could use, in the same pull request.

## Canister helpers (`src/icrc-factory/src/`)

| Item                                                                    | Path                  | What it does                                                         |
| ----------------------------------------------------------------------- | --------------------- | -------------------------------------------------------------------- |
| `caller_is_not_anonymous`                                               | `guards.rs`           | Guard: rejects the anonymous principal.                              |
| `caller_is_controller`                                                  | `guards.rs`           | Guard: accepts only controllers of the factory.                      |
| `read_state`, `mutate_state`                                            | `state.rs`            | The only access to the stable `State`.                               |
| `read_config`, `set_config`                                             | `state.rs`            | Read and write the stored `Config`.                                  |
| `payment_ledger`                                                        | `state.rs`            | The ledger used for ICRC-2 payments (from the config).               |
| `PAYMENT_GUARD`                                                         | `state.rs`            | The PAPI guard; `deduct(payment, fee)` charges a call.               |
| `SignerMethods::fee`                                                    | `methods.rs`          | Fee in cycles of each paid method.                                   |
| `MIN_CYCLES_FOR_CANISTER_CREATION`                                      | `generic.rs`          | Cycles a new canister needs at creation.                             |
| `create_canister_with_ic_mgmt`                                          | `mgmt.rs`             | Creates a canister with settings and cycles.                         |
| `install_wasm`, `upgrade_wasm`                                          | `mgmt.rs`             | Installs or upgrades a wasm with an encoded argument.                |
| `upgrade_ledger_canister`                                               | `canister.rs`         | Upgrades a ledger with the stored ledger wasm and `LedgerArgs`.      |
| `create_default_ledger_init_args`                                       | `ledger.rs`           | `LedgerArgs::Init` with the factory's archive options and ICRC-2 on. |
| `create_default_index_init_args`                                        | `index.rs`            | `IndexArgs::Init` for a ledger id.                                   |
| `upsert_user_canister`                                                  | `user_canister.rs`    | Adds or updates a created canister in its caller's list (max 1000).  |
| `get_stored_ledger_wasm`, `set_ledger_wasm`, `set_ledger_wasm_from_url` | `wasm/ledger_wasm.rs` | The stored ledger wasm.                                              |
| `get_stored_index_wasm`, `set_index_wasm`, `set_index_wasm_from_url`    | `wasm/index_wasm.rs`  | The stored index wasm.                                               |
| `fetch_wasm_from_url`, `transform_wasm_response`                        | `wasm/utils.rs`       | HTTPS outcall for a wasm, and its transform (drops headers).         |

## Types (`src/icrc-factory/src/types/`)

| Type                                                                                                                               | Path                          | Use                                             |
| ---------------------------------------------------------------------------------------------------------------------------------- | ----------------------------- | ----------------------------------------------- |
| `Candid<T>`                                                                                                                        | `candid.rs`                   | Stores any Candid type in stable structures.    |
| `StoredPrincipal`                                                                                                                  | `stored_principal.rs`         | A principal as a stable map key.                |
| `ConfigCell`, `IcrcLedgerWasmCell`, `IcrcIndexWasmCell`, `UserCanisterMap`, `VMem`                                                 | `memory.rs`                   | Stable structure aliases.                       |
| `Args`, `InitArgs`, `Config`                                                                                                       | `config.rs`                   | Install and upgrade argument, stored config.    |
| `UserCanister`, `UserCanisterKind`                                                                                                 | `user_canister.rs`            | A canister created for a caller.                |
| `CreateIcrcLedgerArgs`, `CreateIcrcIndexArgs`, `SetIndexCanisterArgs`, `SetSymbolArgs`, `SetNameArgs`, `UpgradeLedgerCanisterArgs` | `args/create_canister.rs`     | Endpoint arguments.                             |
| `CreateCanisterError`, `CreateCanisterResult`, `SetCanisterResult`                                                                 | `results/create_canister.rs`  | Endpoint results and their error.               |
| `SetWasmResult`                                                                                                                    | `results/set_wasm.rs`         | Result of storing a wasm (its size in bytes).   |
| `ledger_suite::ledger::{init_args, upgrade_args}`                                                                                  | `ledger_suite/ledger/`        | ICRC-1 ledger init and upgrade arguments.       |
| `ledger_suite::index::{init_args, upgrade_args}`                                                                                   | `ledger_suite/index/`         | Index-ng init and upgrade arguments.            |
| `FeatureFlags`                                                                                                                     | `ledger_suite/common.rs`      | Ledger feature flags (`icrc2`).                 |
| `LedgerArgs`, `IndexArgs`                                                                                                          | `../ledger.rs`, `../index.rs` | The variants the ledger suite canisters accept. |

External types come from their crates: `Account` from `icrc_ledger_types`, `PaymentType` and
`PaymentError` from `ic_papi_api`, management canister types from `ic_cdk`.

## Test helpers (`src/icrc-factory/tests/it/utils/`)

| Item                                                          | Path                       | What it does                                                                   |
| ------------------------------------------------------------- | -------------------------- | ------------------------------------------------------------------------------ |
| `setup()`                                                     | `pocketic.rs`              | Deploys the built wasm on a fresh PocketIC instance.                           |
| `BackendBuilder`                                              | `pocketic.rs`              | Custom deploys: `with_arg`, `with_init_args`, `with_controllers`, `with_wasm`. |
| `PicBackend::upgrade_latest_wasm`, `upgrade_with_wasm`        | `pocketic.rs`              | Upgrades the deployed canister.                                                |
| `controller()`, `caller()`, `cycles_ledger_canister_id()`     | `pocketic.rs`              | Test principals.                                                               |
| `PicCanisterTrait::query`, `update`                           | `pocketic/pic_canister.rs` | Typed query and update calls.                                                  |
| `CALLER`, `CONTROLLER`, `USER_1`, `CYCLES_LEDGER_CANISTER_ID` | `mock.rs`                  | Principal texts used by the tests.                                             |

## Scripts (`scripts/`)

| Script                               | What it does                                                           |
| ------------------------------------ | ---------------------------------------------------------------------- |
| `setup <tool>`                       | Installs a tool at the version in `dev-tools.json`.                    |
| `download-immutable.sh <url> <path>` | Downloads once per URL, cached by URL hash.                            |
| `check.canister.installed.sh`        | Whether a canister has a module installed; can print `Init`/`Upgrade`. |
| `check-pricing [network] [pattern]`  | Measures the cycles each paid method costs against its fee.            |
| `generate.sh`                        | Extracts the `.did` and generates the TypeScript bindings.             |
