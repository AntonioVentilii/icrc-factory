# Add or change an endpoint

A new endpoint, or a new argument or result on one, changes the Candid interface of the deployed
canister: get the owner's approval first ([`governance.md`](../governance.md)).

1. **Types.** Put the argument struct in `src/icrc-factory/src/types/args/` and the result
   variant in `types/results/`, deriving `CandidType`, `Deserialize` (and `Serialize`, `Clone`,
   `Eq`, `PartialEq`, `Debug` like their neighbours). A result is a named variant with `Ok` and
   `Err`, never `Result` ([`patterns.md`](../patterns.md#results-and-errors)). Reuse
   `CreateCanisterError` when the failures are the same.
2. **Logic.** Write it in the module that owns the concern ([`structure.md`](../structure.md)),
   reusing the helpers in [`reusability.md`](../reusability.md): `mgmt.rs` for management calls,
   `upgrade_ledger_canister` for a ledger upgrade, `mutate_state` for writes.
3. **Endpoint.** Add the function in `lib.rs` with `#[query]` or `#[update]` and the right guard,
   and a doc comment with the sections that apply (`# Access Control`, `# Arguments`, `# Returns`). A paid method gets a
   `PaidMethod` variant and deducts its fee first ([`patterns.md`](../patterns.md#payment)).
4. **Candid.** `npm run build`, then `npm run did`, and commit the regenerated
   `src/icrc-factory/icrc-factory.did`. `scripts/lint.did.sh` must pass, and CI
   checks that the file is up to date.
5. **Test.** Add a PocketIC test in `src/icrc-factory/tests/it/` that calls the endpoint as an
   allowed and as a rejected caller ([`testing.md`](../testing.md)).
6. **Docs.** Update the README "Public API" section and, if the endpoint adds a pattern or a
   helper, [`patterns.md`](../patterns.md) or [`reusability.md`](../reusability.md).
7. `npm run lint` and `npm run test`, then a `feat:` pull request.
