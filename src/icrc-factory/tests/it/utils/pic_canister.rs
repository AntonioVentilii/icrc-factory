//! A canister on a `PocketIC` instance, and typed calls to it.
use std::sync::Arc;

use candid::{decode_one, encode_one, CandidType, Principal};
use pocket_ic::{PocketIc, RejectResponse};
use serde::de::DeserializeOwned;

pub struct PicCanister {
    /// Shared, because `PocketIc` uses interior mutability for its calls.
    pub pic: Arc<PocketIc>,
    pub canister_id: Principal,
}

impl PicCanister {
    pub fn update<T>(
        &self,
        caller: Principal,
        method: &str,
        arg: impl CandidType,
    ) -> Result<T, String>
    where
        T: DeserializeOwned + CandidType,
    {
        self.update_raw(
            caller,
            method,
            encode_one(arg).expect("encode the argument"),
        )
    }

    /// Makes an update call with an encoded argument, for methods that take more than one.
    pub fn update_raw<T>(&self, caller: Principal, method: &str, arg: Vec<u8>) -> Result<T, String>
    where
        T: DeserializeOwned + CandidType,
    {
        decode(self.pic.update_call(self.canister_id, caller, method, arg))
    }

    pub fn query<T>(
        &self,
        caller: Principal,
        method: &str,
        arg: impl CandidType,
    ) -> Result<T, String>
    where
        T: DeserializeOwned + CandidType,
    {
        self.query_raw(
            caller,
            method,
            encode_one(arg).expect("encode the argument"),
        )
    }

    /// Makes a query call with an encoded argument, for methods that take more than one.
    pub fn query_raw<T>(&self, caller: Principal, method: &str, arg: Vec<u8>) -> Result<T, String>
    where
        T: DeserializeOwned + CandidType,
    {
        decode(self.pic.query_call(self.canister_id, caller, method, arg))
    }
}

fn decode<T>(reply: Result<Vec<u8>, RejectResponse>) -> Result<T, String>
where
    T: DeserializeOwned + CandidType,
{
    let reply = reply.map_err(|e| {
        format!(
            "Call rejected. Code: {:?}, message: {}",
            e.reject_code, e.reject_message
        )
    })?;
    decode_one(&reply).map_err(|e| format!("Decoding failed: {e}"))
}
