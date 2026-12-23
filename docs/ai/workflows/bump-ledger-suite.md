# Move to a new ICRC ledger suite release

The factory installs the ledger and index-ng wasm of one `dfinity/ic` commit, and mirrors that
commit's argument types by hand. Both must move together.

1. **Pick the commit** of a `dfinity/ic` release that ships `ic-icrc1-ledger.wasm.gz` and
   `ic-icrc1-index-ng.wasm.gz`.
2. **Wasm URLs.** Replace `LEDGER_SUITE_COMMIT` in `scripts/set-wasm.sh`. If the new release runs on
   the pinned PocketIC server, move the release in `scripts/test-rust.sh` too.
3. **Argument types.** At the new commit, compare `rs/ledger_suite/icrc1/ledger/src/lib.rs`,
   `rs/ledger_suite/icrc1/index-ng/src/lib.rs` and, for `ArchiveOptions`,
   `rs/ledger_suite/common/ledger_canister_core/src/archive.rs` with the mirrors under
   [`src/icrc-factory/src/types/ledger_suite/`](../../../src/icrc-factory/src/types/ledger_suite/).
   Add new optional fields, and update the commit and line in each doc link
   (`scripts/lint.ledger-suite.sh` fails until all of them are at the new commit).
4. **Defaults.** If a new init field needs a value, set it in `create_default_ledger_init_args`
   (`ledger.rs`) or `create_default_index_init_args` (`index.rs`).
5. `npm run build`, `npm run did` if a type reachable from the Candid interface changed, then
   `npm run lint` and `npm run test`.
6. After the merge, the owner loads the new wasm into each deployed factory with
   `npm run wasm:prod` (or `wasm:juno` locally). Ledgers created before keep their wasm until
   they are upgraded.
