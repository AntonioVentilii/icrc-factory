use candid::Principal;

use crate::types::{
    candid::Candid,
    memory::UserCanisterMap,
    stored_principal::StoredPrincipal,
    user_canister::{UserCanister, UserCanisterKind},
};

const MAX_USER_CANISTER_LIST_LENGTH: usize = 1000;

pub fn upsert_user_canister(
    stored_principal: StoredPrincipal,
    user_canister: &mut UserCanisterMap,
    new_entry: UserCanister,
) {
    let Candid(mut canisters) = user_canister.get(&stored_principal).unwrap_or_default();

    if let Some(existing) = canisters
        .iter_mut()
        .find(|c| c.canister_id == new_entry.canister_id)
    {
        *existing = new_entry;
    } else {
        if canisters.len() == MAX_USER_CANISTER_LIST_LENGTH {
            ic_cdk::trap(&format!(
                "User canister list length should not exceed {MAX_USER_CANISTER_LIST_LENGTH}"
            ));
        }

        canisters.push(new_entry);
    }

    user_canister.insert(stored_principal, Candid(canisters));
}

pub fn owns_ledger(
    stored_principal: &StoredPrincipal,
    user_canister: &UserCanisterMap,
    ledger_id: Principal,
) -> bool {
    user_canister
        .get(stored_principal)
        .unwrap_or_default()
        .iter()
        .any(|c| {
            c.canister_id == ledger_id && c.kind == UserCanisterKind::IcrcLedger && c.installed
        })
}

#[cfg(test)]
mod tests {
    use ic_stable_structures::{
        memory_manager::{MemoryId, MemoryManager},
        DefaultMemoryImpl,
    };

    use super::*;

    #[test]
    fn owns_only_the_installed_ledgers_in_its_own_list() {
        let memory = MemoryManager::init(DefaultMemoryImpl::default());
        let mut user_canister = UserCanisterMap::init(memory.get(MemoryId::new(0)));
        let owner = StoredPrincipal(Principal::from_slice(&[1]));
        let other = StoredPrincipal(Principal::from_slice(&[2]));
        let ledger_id = Principal::from_slice(&[3]);
        let index_id = Principal::from_slice(&[4]);
        let uninstalled_id = Principal::from_slice(&[5]);

        for (canister_id, kind, installed) in [
            (ledger_id, UserCanisterKind::IcrcLedger, true),
            (index_id, UserCanisterKind::IcrcIndex, true),
            (uninstalled_id, UserCanisterKind::IcrcLedger, false),
        ] {
            upsert_user_canister(
                owner,
                &mut user_canister,
                UserCanister {
                    canister_id,
                    kind,
                    installed,
                },
            );
        }

        assert!(owns_ledger(&owner, &user_canister, ledger_id));
        assert!(!owns_ledger(&owner, &user_canister, index_id));
        assert!(!owns_ledger(&owner, &user_canister, uninstalled_id));
        assert!(!owns_ledger(&other, &user_canister, ledger_id));
    }
}
