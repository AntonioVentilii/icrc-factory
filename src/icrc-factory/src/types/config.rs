use candid::{CandidType, Deserialize, Principal};

#[derive(CandidType, Deserialize)]
pub struct InitArgs {
    /// Ledger for the `CallerPaysIcrc2Tokens` and `PatronPaysIcrc2Tokens` payments. The cycles
    /// ledger if not provided.
    pub cycles_ledger: Option<Principal>,
}

#[derive(CandidType, Deserialize)]
pub enum Args {
    Init(InitArgs),
    Upgrade,
}

#[derive(CandidType, Deserialize, Clone, Debug, Eq, PartialEq)]
pub struct Config {
    /// Ledger for the `CallerPaysIcrc2Tokens` and `PatronPaysIcrc2Tokens` payments.
    pub cycles_ledger: Principal,
}

impl From<InitArgs> for Config {
    /// Creates a new `Config` from the provided `InitArgs`.
    fn from(arg: InitArgs) -> Self {
        let InitArgs { cycles_ledger } = arg;
        let cycles_ledger =
            cycles_ledger.unwrap_or_else(ic_papi_api::cycles::cycles_ledger_canister_id);
        Config { cycles_ledger }
    }
}
