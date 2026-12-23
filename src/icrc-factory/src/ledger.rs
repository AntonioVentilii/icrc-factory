use candid::{Nat, Principal};

use crate::types::{
    args::create_canister::CreateIcrcLedgerArgs,
    ledger_suite::{
        common::FeatureFlags,
        ledger::{
            init_args::{ArchiveOptions, InitArgs},
            LedgerArgs,
        },
    },
};

const DEFAULT_SYMBOL: &str = "TKN";
const DEFAULT_NAME: &str = "ICRC Token";
const DEFAULT_TRANSFER_FEE: u64 = 10_000;
const DEFAULT_DECIMALS: u8 = 8;

/// Once this many blocks are in the ledger, it moves the oldest ones to an archive.
const ARCHIVE_TRIGGER_BLOCKS: usize = 2_000;
const ARCHIVE_BATCH_BLOCKS: usize = 1_000;
const ARCHIVE_CREATION_CYCLES: u64 = 10_000_000_000_000;

/// Fills what `args` leaves out with the factory's defaults; `caller` is the default minter.
pub fn create_default_ledger_init_args(
    args: CreateIcrcLedgerArgs,
    caller: Principal,
) -> LedgerArgs {
    LedgerArgs::Init(InitArgs {
        token_symbol: args.symbol.unwrap_or_else(|| DEFAULT_SYMBOL.to_string()),
        token_name: args.name.unwrap_or_else(|| DEFAULT_NAME.to_string()),
        transfer_fee: Nat::from(args.transfer_fee.unwrap_or(DEFAULT_TRANSFER_FEE)),
        decimals: Some(args.decimals.unwrap_or(DEFAULT_DECIMALS)),
        metadata: vec![],
        feature_flags: Some(FeatureFlags { icrc2: true }),
        minting_account: args.minting_account.unwrap_or_else(|| caller.into()),
        initial_balances: vec![],
        archive_options: ArchiveOptions {
            num_blocks_to_archive: ARCHIVE_BATCH_BLOCKS,
            trigger_threshold: ARCHIVE_TRIGGER_BLOCKS,
            controller_id: ic_cdk::id(),
            cycles_for_archive_creation: Some(ARCHIVE_CREATION_CYCLES),
            max_transactions_per_response: None,
            max_message_size_bytes: None,
            node_max_memory_size_bytes: None,
            more_controller_ids: None,
        },
        index_principal: None,
        fee_collector_account: None,
        max_memo_length: None,
    })
}
