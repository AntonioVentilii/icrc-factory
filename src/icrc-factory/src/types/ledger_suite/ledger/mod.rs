pub mod init_args;
pub mod upgrade_args;

use candid::{CandidType, Deserialize};
use serde::Serialize;

use self::{init_args::InitArgs, upgrade_args::UpgradeArgs};

/// <https://github.com/dfinity/ic/blob/e446c64d99a97e38166be23ff2bfade997d15ff7/rs/ledger_suite/icrc1/ledger/src/lib.rs#L509>
#[derive(Clone, Eq, PartialEq, Debug, CandidType, Deserialize, Serialize)]
pub enum LedgerArgs {
    Init(InitArgs),
    Upgrade(Option<UpgradeArgs>),
}
