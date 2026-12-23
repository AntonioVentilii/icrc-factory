use ic_cdk::api::management_canister::http_request::{
    http_request, CanisterHttpRequestArgument, HttpHeader, HttpMethod, HttpResponse, TransformArgs,
    TransformContext,
};

const MAX_WASM_BYTES: u64 = 2_000_000;

/// An upper bound: the system refunds what the outcall does not use.
const OUTCALL_CYCLES: u128 = 50_000_000_000;

pub async fn fetch_wasm_from_url(url: String) -> Result<Vec<u8>, String> {
    let request = CanisterHttpRequestArgument {
        url,
        max_response_bytes: Some(MAX_WASM_BYTES),
        method: HttpMethod::GET,
        headers: vec![HttpHeader {
            name: "User-Agent".to_string(),
            value: "IC-Canister".to_string(),
        }],
        body: None,
        transform: Some(TransformContext::from_name(
            "transform_wasm_response".to_string(),
            vec![],
        )),
    };

    let (response,) = http_request(request, OUTCALL_CYCLES)
        .await
        .map_err(|(code, msg)| format!("HTTP request failed: {code:?} - {msg}"))?;

    if response.status != 200u64 {
        return Err(format!(
            "HTTP error: status {} - message {:?}",
            response.status, response.body
        ));
    }

    Ok(response.body)
}

/// Drops the headers: they can differ between nodes, which then would not agree on the response.
pub fn transform_wasm_response(args: TransformArgs) -> HttpResponse {
    HttpResponse {
        headers: vec![],
        ..args.response
    }
}
