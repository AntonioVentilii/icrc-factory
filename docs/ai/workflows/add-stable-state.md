# Persist something new across upgrades

Stable memory belongs to the mainnet canister: a mistake here loses or corrupts state on the next
upgrade. Get the owner's approval first ([`governance.md`](../governance.md)).

1. **Type.** A fixed-size key or value implements `Storable` like `StoredPrincipal`
   ([`types/stored_principal.rs`](../../../src/icrc-factory/src/types/stored_principal.rs)); any
   other value is wrapped in `Candid<T>` ([`types/candid.rs`](../../../src/icrc-factory/src/types/candid.rs)).
   New fields of a stored Candid type must be `Option` so values written before still decode.
2. **Alias.** Add the stable structure type to
   [`types/memory.rs`](../../../src/icrc-factory/src/types/memory.rs) (`StableCell` for one value,
   `StableBTreeMap` for a map).
3. **Memory id.** Add a `const ..._MEMORY_ID: MemoryId = MemoryId::new(n)` in
   [`state.rs`](../../../src/icrc-factory/src/state.rs) with an id never used before (ids in use:
   0, 2, 3, 4; never reuse 1 or any other id that may have held data), a field in `State`, and its
   `init` in the `STATE` thread local.
4. **Access.** Read and write only through `read_state` and `mutate_state`; add a small accessor
   module (like `user_canister.rs`) when more than one place needs it.
5. **Test.** Cover the endpoint that writes it with a PocketIC test; for a change to an existing
   stored type, add an upgrade test that writes with the old wasm and reads with the new one.
6. Update [`structure.md`](../structure.md) and [`reusability.md`](../reusability.md).
