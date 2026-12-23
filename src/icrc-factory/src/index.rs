use candid::Principal;

use crate::types::ledger_suite::index::{init_args::InitArgs, IndexArgs};

pub fn create_default_index_init_args(ledger_id: Principal) -> IndexArgs {
    IndexArgs::Init(InitArgs {
        ledger_id,
        retrieve_blocks_from_ledger_interval_seconds: None,
    })
}
