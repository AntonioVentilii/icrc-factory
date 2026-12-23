# Testing

## Where tests live

- **Integration tests with PocketIC**: `src/icrc-factory/tests/it/`, one test binary (`main.rs`
  declares the test modules). They deploy the release wasm on a local PocketIC instance and call it
  through Candid, so they test the canister through its public surface (rule 10): install, upgrade
  and `config` in `config.rs`, creating ledgers and indexes in `creation.rs`, access, payment and
  listing in `endpoints.rs`, loading a wasm from a URL in `wasm_from_url.rs`.
- **Unit tests**: `#[cfg(test)] mod tests` next to pure logic, such as paging in `user_canisters.rs`
  and stored bytes in `types/stored_principal.rs`.

## How a test is written

- One file per concern, one test per behaviour, named `test_<what>_<outcome>` in the integration
  tests. Loop over the callers or methods that behave alike instead of copying the test.
- Deploy with `setup()`, or with `BackendBuilder::default()...deploy()` for a custom argument,
  wasm or controllers ([`utils/pocketic.rs`](../../src/icrc-factory/tests/it/utils/pocketic.rs)).
- Call with `factory.query(caller, "method", args)` or `.update(...)`, typed on the result
  ([`utils/`](../../src/icrc-factory/tests/it/utils/)).
- Use the principals from `controller()`, `caller()` and `mock.rs`; add new ones to `mock.rs`.
- A rejected call (a failing guard) comes back as `Err`; assert on `is_err()` or on the message.
- Tests may use `expect` and `unwrap`. clippy runs only on the canister crate for the wasm
  target, so `clippy.toml` does not reach the tests.
- An ingress message cannot attach cycles: `setup_with_payer` pays creations in ICRC-2 tokens.
- To answer an HTTPS outcall, stop the automatic rounds (`without_auto_progress` or
  `stop_progress`), or PocketIC sends the request for real.

## Commands

```bash
npm run build   # the tests load target/wasm32-unknown-unknown/release/icrc_factory.wasm
npm run test    # downloads the ledger suite wasms once, then runs cargo test
```

`scripts/test-rust.sh` pins the ledger suite release the tests create canisters with. It is older than
the one the factory deploys, because it must run on the pinned PocketIC server. `BACKEND_WASM_PATH`
overrides the factory wasm the tests load. The `pocket-ic` crate version is pinned in
the root `Cargo.toml` to match the PocketIC server, see the comment there.
