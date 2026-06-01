// Confidential predicate guest (Solana settlement variant).
//
// Reads a PRIVATE balance + PUBLIC threshold (Borsh via stdin), evaluates
// `balance >= threshold`, and commits ONLY the boolean result + threshold to
// the journal (Borsh). The private balance is never committed — it does not
// appear in the journal, the receipt, or anything that reaches Solana.
//
// This uses env::stdin()/env::journal() with Borsh (not env::read/commit which
// use RISC Zero serde) so the on-chain program can Borsh-deserialize the
// journal — matching the RISC Zero counter example's convention.

use borsh::{BorshDeserialize, BorshSerialize};
use risc0_zkvm::guest::env;
use shared::{EligibilityInput, EligibilityResult};

fn main() {
    // PRIVATE input via Borsh stdin. The balance is secret.
    let input = EligibilityInput::deserialize_reader(&mut env::stdin()).unwrap();

    // The confidential predicate.
    let eligible = input.private_balance >= input.threshold;

    // Commit ONLY the public result + threshold. Never the balance.
    let output = EligibilityResult {
        eligible,
        threshold: input.threshold,
    };
    output.serialize(&mut env::journal()).unwrap();
}
