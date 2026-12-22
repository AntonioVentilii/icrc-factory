# Testing

## Where tests live

- **Integration tests with PocketIC**: `src/icrc-factory/tests/it/`, one test binary (`main.rs`
  declares the test modules). They deploy the release wasm on a local PocketIC instance and call
  it through Candid, so they test the canister through its public surface (rule 10). Today they
  cover `init`, `config` and its guard ([`config.rs`](../../src/icrc-factory/tests/it/config.rs)).
- **Unit tests**: none yet. Pure logic (argument building, list updates, pagination) can be
  tested with `#[cfg(test)] mod tests` next to the code it tests.

## How a test is written

- Group tests by endpoint or concern in `mod` blocks (`mod init`, `mod upgrade`), named
  `test_<what>_<outcome>`.
- Deploy with `setup()`, or with `BackendBuilder::default()...deploy()` for a custom argument,
  wasm or controllers ([`utils/pocketic.rs`](../../src/icrc-factory/tests/it/utils/pocketic.rs)).
- Call with `pic_setup.query(caller, "method", args)` or `.update(...)`, typed on the result
  ([`utils/pocketic/pic_canister.rs`](../../src/icrc-factory/tests/it/utils/pocketic/pic_canister.rs)).
- Use the principals from `controller()`, `caller()` and `mock.rs`; add new ones to `mock.rs`.
- A rejected call (a failing guard) comes back as `Err`; assert on `is_err()` or on the message.
- Tests may use `expect` and `unwrap`. clippy runs only on the canister crate for the wasm
  target, so `clippy.toml` does not reach the tests.

## Known gaps

- The `mod upgrade` tests in `config.rs` are `#[ignore]`d with the note that they fail for rate
  limitation reasons. Run them by hand with `cargo test -- --ignored`.
- No test covers ledger or index creation, payments, or the `set_*` endpoints yet. A test that
  creates a ledger needs the ledger wasm loaded into the factory first.

## Commands

```bash
npm run build   # the tests load target/wasm32-unknown-unknown/release/icrc_factory.wasm
npm run test    # cargo test --all-features with RUSTFLAGS="-D warnings"
```

`BACKEND_WASM_PATH` overrides the wasm the tests load. The `pocket-ic` crate version is pinned in
the root `Cargo.toml` to match the PocketIC server, see the comment there.
