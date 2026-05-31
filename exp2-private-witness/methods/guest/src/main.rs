//! Experiment 2 (Layer 1) — Private-witness privacy primitive.
//!
//! This proves the CORE MECHANIC that makes the confidential-compute idea
//! work: a secret can be read as a PRIVATE input, computed over, and only a
//! PUBLIC result committed to the journal — the secret never appears in the
//! journal and therefore never goes on-chain.
//!
//! In RISC Zero:
//!   - env::read()   reads PRIVATE inputs (witnesses). These are known to the
//!                   prover but are NOT in the journal and NOT revealed by the
//!                   receipt.
//!   - env::commit() writes PUBLIC outputs to the JOURNAL. Anything committed
//!                   is revealed to the verifier and would go on-chain.
//!
//! The privacy guarantee under test:
//!   "private_balance is read but NEVER committed; only the boolean result
//!    and the public threshold appear in the journal."
//!
//! NOTE (Layer 2 / LEZ): in the full system, `private_balance` originates from
//! a Logos SHIELDED ACCOUNT and is bound to a commitment so the prover itself
//! is constrained to use the real shielded value. That binding is the
//! Logos-specific part. Here we test the RISC Zero privacy mechanic in
//! isolation; see README for where the LEZ shielded-account API plugs in.

use risc0_zkvm::guest::env;

fn main() {
    // PRIVATE WITNESS — the secret balance. Read, never committed.
    let private_balance: u64 = env::read();

    // PUBLIC INPUT — the threshold. Safe to reveal.
    let threshold: u64 = env::read();

    // The confidential computation: an eligibility predicate.
    let is_eligible: bool = private_balance >= threshold;

    // Commit ONLY public outputs to the journal.
    // The journal is what the verifier sees and what would go on-chain.
    env::commit(&is_eligible);
    env::commit(&threshold);

    // ------------------------------------------------------------------
    // DELIBERATE NON-LEAK: we do NOT commit the balance.
    // If you UNCOMMENT the next line, the secret would leak into the
    // journal — the host test asserts the journal does NOT contain it.
    //
    //     env::commit(&private_balance);   // <-- THIS WOULD BREAK PRIVACY
    // ------------------------------------------------------------------
}
