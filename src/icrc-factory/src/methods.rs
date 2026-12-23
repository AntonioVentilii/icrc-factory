/// To create a canister, at least 500 billion cycles are needed to cover the base fee and
/// installation cost.
const MIN_CYCLES_FOR_CANISTER_CREATION: u64 = 500_000_000_000;

/// Set with the aid of `scripts/check-pricing`.
const CYCLES_ABOVE_MINIMUM: u64 = 400_000_000_000;

pub enum SignerMethods {
    CreateIcrcLedger,
    CreateIcrcIndex,
}

impl SignerMethods {
    /// The cost, in cycles, of every paid API method.
    #[must_use]
    pub fn fee(&self) -> u64 {
        match self {
            SignerMethods::CreateIcrcLedger | SignerMethods::CreateIcrcIndex => {
                MIN_CYCLES_FOR_CANISTER_CREATION + CYCLES_ABOVE_MINIMUM
            }
        }
    }
}
