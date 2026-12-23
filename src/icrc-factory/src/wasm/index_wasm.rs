use crate::{
    state::{mutate_state, read_state},
    wasm::utils::fetch_wasm_from_url,
};

pub fn get_stored_index_wasm() -> Vec<u8> {
    read_state(|s| s.icrc_index_wasm.get().clone())
}

pub fn set_index_wasm(wasm: Vec<u8>) {
    mutate_state(|s| {
        s.icrc_index_wasm.set(wasm);
    });
}

pub async fn set_index_wasm_from_url(url: String) -> Result<usize, String> {
    let wasm = fetch_wasm_from_url(url).await?;
    let len = wasm.len();
    set_index_wasm(wasm);
    Ok(len)
}
