use candid::{decode_one, encode_one, Principal};
use icrc_factory::types::results::set_wasm::SetWasmResult;
use pocket_ic::common::rest::{
    CanisterHttpHeader, CanisterHttpReply, CanisterHttpResponse, MockCanisterHttpResponse,
};

use crate::utils::pocketic::{caller, controller, BackendBuilder, PicBackend};

const URL: &str = "https://example.com/some.wasm.gz";
const METHODS: [&str; 2] = ["set_ledger_wasm_from_url", "set_index_wasm_from_url"];

/// Calls `method` with [`URL`], and answers its outcall with `status` and `body`. Every node gets a
/// different header, as real servers do with dates and request ids.
fn set_wasm_from_url(
    factory: &PicBackend,
    method: &str,
    status: u16,
    body: &[u8],
) -> SetWasmResult {
    let pic = &factory.pic;
    let call = pic
        .submit_call(
            factory.canister_id,
            controller(),
            method,
            encode_one(URL).expect("encode the url"),
        )
        .expect("Failed to submit the call");
    pic.tick();
    pic.tick();

    let requests = pic.get_canister_http();
    let [request] = requests.as_slice() else {
        panic!("Expected one outcall, got {requests:?}");
    };
    assert_eq!(request.url, URL);

    let nodes = pic.topology().subnet_configs[&request.subnet_id]
        .node_ids
        .len();
    let mut responses = (0..nodes).map(|node| {
        CanisterHttpResponse::CanisterHttpReply(CanisterHttpReply {
            status,
            headers: vec![CanisterHttpHeader {
                name: "x-request-id".to_string(),
                value: node.to_string(),
            }],
            body: body.to_vec(),
        })
    });
    pic.mock_canister_http_response(MockCanisterHttpResponse {
        subnet_id: request.subnet_id,
        request_id: request.request_id,
        response: responses.next().expect("a subnet has nodes"),
        additional_responses: responses.collect(),
    });

    let reply = pic.await_call(call).expect("The call was rejected");
    decode_one(&reply).expect("decode the result")
}

#[test]
fn test_set_wasm_from_url_returns_the_stored_size() {
    let factory = BackendBuilder::default().without_auto_progress().deploy();

    for method in METHODS {
        assert_eq!(
            set_wasm_from_url(&factory, method, 200, b"wasm"),
            SetWasmResult::Ok(4),
            "{method}"
        );
    }
}

#[test]
fn test_set_wasm_from_url_reports_an_http_error() {
    let factory = BackendBuilder::default().without_auto_progress().deploy();

    for method in METHODS {
        let SetWasmResult::Err(message) = set_wasm_from_url(&factory, method, 404, b"") else {
            panic!("{method} accepted a 404");
        };
        assert!(message.contains("status 404"), "{method}: {message}");
    }
}

#[test]
fn test_set_wasm_from_url_is_for_controllers_only() {
    let factory = BackendBuilder::default().deploy();

    for user in [caller(), Principal::anonymous()] {
        for method in METHODS {
            let result = factory.pic.update_call(
                factory.canister_id,
                user,
                method,
                encode_one(URL).expect("encode the url"),
            );
            assert!(result.is_err(), "{method}: {result:?}");
        }
    }
}
