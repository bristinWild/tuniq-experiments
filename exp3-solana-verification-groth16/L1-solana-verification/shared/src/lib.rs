// Shared types between the guest (proves), host (submits), and on-chain
// program (verifies). Borsh-encoded because that is the common Solana format
// and the on-chain program deserializes the journal with Borsh.
//
// Anchor uses Borsh 0.10.x — pin the same version in this crate for
// compatibility (see Cargo.toml), exactly as the RISC Zero counter example does.

use borsh::{BorshDeserialize, BorshSerialize};

/// The PUBLIC output of the confidential predicate, committed to the journal.
///
/// IMPORTANT: the private balance is NOT here. Only the boolean result and the
/// public threshold are revealed. This is the same privacy property proven in
/// Experiment 2 Layer 1, expressed in Borsh form for Solana settlement.
#[derive(Debug, BorshSerialize, BorshDeserialize, Clone, Hash)]
pub struct EligibilityResult {
    /// Whether the (private) balance met the threshold.
    pub eligible: bool,
    /// The public threshold the predicate was evaluated against.
    pub threshold: u64,
}

/// The PRIVATE input to the guest. Read via stdin, never committed.
#[derive(Debug, BorshSerialize, BorshDeserialize, Clone)]
pub struct EligibilityInput {
    /// The secret balance. Never appears in the journal or on-chain.
    pub private_balance: u64,
    /// The public threshold.
    pub threshold: u64,
}
