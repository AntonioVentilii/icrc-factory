# Move to a new ICRC ledger suite release

The factory installs the ledger and index-ng wasm of one `dfinity/ic` commit, and mirrors that
commit's argument types by hand. Both must move together.

1. **Pick the commit** of a `dfinity/ic` release that ships `ic-icrc1-ledger.wasm.gz` and
   `ic-icrc1-index-ng.wasm.gz`.
2. **Wasm URLs.** Replace the commit hash in the `wasm:*` scripts of
   [`package.json`](../../../package.json) (it appears once per script; keep all of them on the
   same commit).
3. **Argument types.** Compare `rs/ledger_suite/icrc1/ledger/src/lib.rs` and
   `rs/ledger_suite/icrc1/index-ng/src/lib.rs` at the new commit with the mirrors under
   [`src/icrc-factory/src/types/ledger_suite/`](../../../src/icrc-factory/src/types/ledger_suite/).
   Add new optional fields, and update the commit and line in each doc link.
4. **Defaults.** If a new init field needs a value, set it in `create_default_ledger_init_args`
   (`ledger.rs`) or `create_default_index_init_args` (`index.rs`).
5. `npm run build`, `npm run did` if a type reachable from the Candid interface changed, then
   `npm run lint` and `npm run test`.
6. After the merge, the owner loads the new wasm into each deployed factory with
   `npm run wasm:prod` (or `wasm:juno` locally). Ledgers created before keep their wasm until
   they are upgraded.
