use candid::{decode_one, encode_one, Principal};
use icrc_factory::types::{
    args::create_canister::CreateIcrcIndexArgs, results::set_wasm::SetWasmResult,
};
use pocket_ic::common::rest::{
    CanisterHttpHeader, CanisterHttpReply, CanisterHttpResponse, MockCanisterHttpResponse,
};

use crate::utils::{
    ledger_suite::{create, setup_with_payer, wasm, DEFAULT_LEDGER, INDEX_WASM, LEDGER_WASM},
    pic_canister::PicCanister,
    pocketic::{caller, controller, BackendBuilder},
};

const URL: &str = "https://example.com/some.wasm.gz";
const MAX_ROUNDS: usize = 20;
const METHODS: [&str; 2] = ["set_ledger_wasm_from_url", "set_index_wasm_from_url"];

/// Calls `method` with [`URL`], and answers its outcall with `status` and `body`. Every node gets a
/// different header, as real servers do with dates and request ids.
fn set_wasm_from_url(
    factory: &PicCanister,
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

    let request = (0..MAX_ROUNDS)
        .find_map(|_| {
            pic.tick();
            pic.get_canister_http().pop()
        })
        .expect("The factory made no outcall");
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
fn test_canisters_are_created_with_the_wasms_from_url() {
    let (factory, payment) = setup_with_payer(caller());
    factory.pic.stop_progress();

    for (method, path) in METHODS.into_iter().zip([LEDGER_WASM, INDEX_WASM]) {
        let stored = wasm(path);
        factory
            .update::<()>(
                controller(),
                method.trim_end_matches("_from_url"),
                Vec::<u8>::new(),
            )
            .expect("Failed to clear the wasm");

        assert_eq!(
            set_wasm_from_url(&factory, method, 200, &stored),
            SetWasmResult::Ok(stored.len()),
            "{method}"
        );
    }

    let ledger = create(
        &factory,
        caller(),
        "create_icrc_ledger",
        DEFAULT_LEDGER,
        payment.clone(),
    );
    create(
        &factory,
        caller(),
        "create_icrc_index",
        CreateIcrcIndexArgs {
            ledger_id: ledger.canister_id,
        },
        payment,
    );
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
