use crate::types::{
    candid::Candid, memory::UserCanisterMap, stored_principal::StoredPrincipal,
    user_canister::UserCanister,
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

/// Skips `offset` canisters across all the users, and returns at most `limit`.
pub fn canisters_page(
    user_canister: &UserCanisterMap,
    offset: u64,
    limit: u64,
) -> Vec<UserCanister> {
    user_canister
        .values()
        .flat_map(|Candid(canisters)| canisters)
        .skip(to_usize(offset))
        .take(to_usize(limit))
        .collect()
}

/// Saturates, because no list is longer than `usize::MAX`.
fn to_usize(value: u64) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use candid::Principal;
    use ic_stable_structures::{
        memory_manager::{MemoryId, MemoryManager},
        DefaultMemoryImpl,
    };

    use super::*;
    use crate::types::user_canister::UserCanisterKind;

    /// Three users with canisters 0 to 4: one has 0 and 1, one has 2, one has 3 and 4.
    fn five_canisters() -> UserCanisterMap {
        let memory = MemoryManager::init(DefaultMemoryImpl::default());
        let mut user_canister = UserCanisterMap::init(memory.get(MemoryId::new(0)));
        for (user, canister) in [(1, 0), (1, 1), (2, 2), (3, 3), (3, 4)] {
            upsert_user_canister(
                StoredPrincipal(Principal::from_slice(&[user])),
                &mut user_canister,
                UserCanister {
                    canister_id: Principal::from_slice(&[canister]),
                    kind: UserCanisterKind::IcrcLedger,
                    installed: true,
                },
            );
        }
        user_canister
    }

    fn page(offset: u64, limit: u64) -> Vec<u8> {
        canisters_page(&five_canisters(), offset, limit)
            .iter()
            .map(|canister| canister.canister_id.as_slice()[0])
            .collect()
    }

    #[test]
    fn a_page_spans_users() {
        assert_eq!(page(1, 3), [1, 2, 3]);
    }

    #[test]
    fn pages_stop_at_the_end() {
        assert_eq!(page(4, 50), [4]);
        assert!(page(5, 50).is_empty());
        assert!(page(u64::MAX, u64::MAX).is_empty());
    }

    #[test]
    fn a_limit_of_zero_is_empty() {
        assert!(page(0, 0).is_empty());
    }
}
