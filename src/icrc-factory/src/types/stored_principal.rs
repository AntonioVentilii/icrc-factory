use std::borrow::Cow;

use candid::Principal;
use ic_stable_structures::storable::{Bound, Storable};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct StoredPrincipal(pub Principal);
impl Storable for StoredPrincipal {
    const BOUND: Bound = Principal::BOUND;

    fn to_bytes(&self) -> Cow<'_, [u8]> {
        self.0.to_bytes()
    }

    fn into_bytes(self) -> Vec<u8> {
        self.0.into_bytes()
    }

    fn from_bytes(bytes: Cow<'_, [u8]>) -> Self {
        Self(Principal::from_bytes(bytes))
    }
}

#[cfg(test)]
mod tests {
    use ic_stable_structures::storable::Blob;

    use super::*;

    /// The deployed canister holds keys written as `Blob<29>`, which must stay readable.
    #[test]
    fn is_stored_like_a_blob_of_29_bytes() {
        for len in [0, 1, 10, 29] {
            let bytes = vec![7u8; len];
            let principal = StoredPrincipal(Principal::from_slice(&bytes));
            let blob =
                Blob::<29>::try_from(bytes.as_slice()).expect("a principal fits in 29 bytes");

            assert_eq!(principal.to_bytes(), blob.to_bytes());
            assert_eq!(StoredPrincipal::from_bytes(blob.to_bytes()), principal);
        }

        assert_eq!(
            StoredPrincipal::BOUND.max_size(),
            Blob::<29>::BOUND.max_size()
        );
        assert_eq!(
            StoredPrincipal::BOUND.is_fixed_size(),
            Blob::<29>::BOUND.is_fixed_size()
        );
    }
}
