use core::ops::Deref;
use std::borrow::Cow;

use candid::{CandidType, Deserialize};
use ic_cdk::trap;
use ic_stable_structures::storable::{Bound, Storable};

#[derive(Default)]
pub struct Candid<T>(pub T)
where
    T: CandidType + for<'de> Deserialize<'de>;

impl<T> Storable for Candid<T>
where
    T: CandidType + for<'de> Deserialize<'de>,
{
    const BOUND: Bound = Bound::Unbounded;

    fn to_bytes(&self) -> Cow<'_, [u8]> {
        Cow::Owned(
            candid::encode_one(&self.0)
                .unwrap_or_else(|e| trap(&format!("Failed to encode a stored value: {e}"))),
        )
    }

    fn into_bytes(self) -> Vec<u8> {
        self.to_bytes().to_vec()
    }

    fn from_bytes(bytes: Cow<'_, [u8]>) -> Self {
        Self(
            candid::decode_one(bytes.as_ref())
                .unwrap_or_else(|e| trap(&format!("Failed to decode a stored value: {e}"))),
        )
    }
}

impl<T> Deref for Candid<T>
where
    T: CandidType + for<'de> Deserialize<'de>,
{
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}
