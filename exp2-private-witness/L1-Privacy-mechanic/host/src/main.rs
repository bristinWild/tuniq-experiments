//! Experiment 2 (Layer 1) — Host: prove the privacy property.
//!
//! What this demonstrates:
//!   1. A secret `private_balance` is supplied as a PRIVATE witness.
//!   2. A real proof is generated.
//!   3. The JOURNAL (public output) is forensically inspected:
//!        - it does NOT contain the secret balance bytes  (privacy holds)
//!        - it DOES contain the correct boolean result     (correctness holds)
//!   4. The receipt verifies.
//!
//! This is the RISC Zero privacy mechanic in isolation. In the full system the
//! private witness is bound to a Logos shielded account (Layer 2 / LEZ) so the
//! prover cannot substitute a fake balance. See README.

use methods::{ELIGIBILITY_ELF, ELIGIBILITY_ID};
use risc0_zkvm::{default_prover, ExecutorEnv};

fn main() {
    println!("=== Experiment 2 (Layer 1): private-witness privacy primitive ===\n");

    // The SECRET. In the real system this comes from a Logos shielded account.
    let private_balance: u64 = 5_000;
    // The PUBLIC parameter.
    let threshold: u64 = 1_000;

    println!("Secret (private witness): balance = {}", private_balance);
    println!("Public input:             threshold = {}", threshold);
    println!("Expected result:          eligible = {}\n", private_balance >= threshold);

    // Build env: balance is private witness, threshold is public-ish input.
    // (Both are written the same way here; the PRIVACY comes from what the
    //  guest COMMITS, not from how inputs are written. The guest commits only
    //  the boolean + threshold, never the balance.)
    let env = ExecutorEnv::builder()
        .write(&private_balance)
        .unwrap()
        .write(&threshold)
        .unwrap()
        .build()
        .unwrap();

    println!("Proving... (real STARK, slow on CPU)");
    let prover = default_prover();
    let receipt = prover.prove(env, ELIGIBILITY_ELF).unwrap().receipt;
    println!("Proof generated.\n");

    // ---- FORENSIC PRIVACY CHECK ----
    let journal_bytes: &[u8] = &receipt.journal.bytes;
    println!("Journal (public output) raw bytes: {:?}", journal_bytes);
    println!("Journal length: {} bytes\n", journal_bytes.len());

    // 1) The secret balance must NOT appear in the journal.
    //    Check every byte-window for the little-endian encoding of the balance.
    let secret_le = private_balance.to_le_bytes();
    let leaked = journal_bytes
        .windows(secret_le.len())
        .any(|w| w == secret_le);

    if leaked {
        println!("PRIVACY: FAIL — the secret balance appears in the journal!");
    } else {
        println!("PRIVACY: PASS — secret balance is NOT present in the journal.");
    }

    // 2) The public result must be correct and present.
    //    The guest committed (bool, u64 threshold). Decode them.
    let (decoded_eligible, decoded_threshold): (bool, u64) =
        receipt.journal.decode().unwrap();
    println!(
        "CORRECTNESS: decoded from journal -> eligible = {}, threshold = {}",
        decoded_eligible, decoded_threshold
    );
    let correctness_ok =
        decoded_eligible == (private_balance >= threshold) && decoded_threshold == threshold;
    println!(
        "CORRECTNESS: {}",
        if correctness_ok { "PASS" } else { "FAIL" }
    );

    // 3) The receipt must verify.
    receipt.verify(ELIGIBILITY_ID).unwrap();
    println!("VERIFICATION: PASS — receipt verifies against the guest image ID.\n");

    // ---- Summary ----
    println!("=== Summary ===");
    println!("  Privacy (secret absent from journal): {}", if leaked { "FAIL" } else { "PASS" });
    println!("  Correctness (result matches):         {}", if correctness_ok { "PASS" } else { "FAIL" });
    println!("  Verification (receipt valid):         PASS");
    println!("\nThis proves the RISC Zero privacy MECHANIC: a secret can be");
    println!("computed over and only a public result revealed. The Logos-specific");
    println!("step (binding the witness to a shielded account) is Layer 2 — see README.");
}
