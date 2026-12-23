pub mod init_args;
pub mod upgrade_args;

use candid::{CandidType, Deserialize};
use serde::Serialize;

use self::init_args::InitArgs;

/// Only installs: the factory never upgrades an index.
/// <https://github.com/dfinity/ic/blob/e446c64d99a97e38166be23ff2bfade997d15ff7/rs/ledger_suite/icrc1/index-ng/src/lib.rs#L11>
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub enum IndexArgs {
    Init(InitArgs),
}
