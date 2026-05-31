# Experiment 2 — Private Witness (the moat)

**Question:** Can a secret value be computed over inside the zkVM, with only a
public result revealed — the secret never appearing in the journal or on-chain?

This is the experiment that, fully realized, makes **Logos irreplaceable**:
vanilla RISC Zero can prove computation, but only Logos's privacy layer provides
an *on-chain* privacy guarantee for the secret input.

Because this experiment spans both a generic zkVM mechanic and a
Logos-specific binding, it is split into two layers.

---

## Two Layers (read this first)

### Layer 1 — The privacy mechanic (this code, runnable today)

The core mechanic — "read a secret as a private witness, compute over it, commit
only a public result" — is a **plain RISC Zero capability**:

- `env::read()` reads PRIVATE inputs (witnesses). Known to the prover, **not**
  in the journal, **not** revealed by the receipt.
- `env::commit()` writes PUBLIC outputs to the JOURNAL. Revealed to the verifier;
  this is what would go on-chain.

**This layer is fully implemented and runnable.** It proves the mechanic: a
secret balance is computed against a threshold, and only the boolean result +
the public threshold are committed. The host then forensically inspects the
journal to confirm the secret is absent.

### Layer 2 — The Logos shielded-account binding (you wire this)

Layer 1 proves the secret is absent from the journal. But on its own, the prover
could substitute a *fake* balance — nothing binds the private witness to a real,
on-chain value. **That binding is the Logos-specific part**, and it is what makes
the privacy guarantee meaningful on-chain:

- The secret balance lives in a **Logos shielded account** (the
  `PrivacyPreservingTransaction` / shielded-account mechanism from LP-0013).
- The private witness fed to the guest is **bound to the shielded account's
  commitment**, so the prover is constrained to use the real value.
- The result settles back with the privacy guarantee intact end-to-end.

This layer uses LEZ's actual privacy API, which you have hands-on experience with
from LP-0013. See "Wiring Layer 2" below for exactly where it plugs in.

---

## What Layer 1 Proves (and what it does not)

**Proves:**
- A secret can be read as a private witness and computed over.
- Only the public result reaches the journal; the secret is forensically absent.
- The receipt verifies and the public result is correct.

**Does NOT prove (Layer 2's job):**
- That the secret is bound to a real on-chain shielded value (anti-substitution).
- That Logos's privacy layer protects the secret end-to-end on-chain.

So Layer 1 answers "does the privacy mechanic work?" (yes). Layer 2 answers "is
the secret genuinely protected on Logos, not just absent from one journal?" —
which is the actual moat and requires LEZ.

---

## Run (Layer 1)

Requires the RISC Zero toolchain (same as LP-0013 / Experiment 1), `r0vm` 3.0.

```bash
cd exp2-private-witness
cargo run --release -p host
```

This generates a **real proof** (slow on CPU — expect several seconds), then runs
the privacy and correctness checks.

## Expected output (Layer 1)

```
Secret (private witness): balance = 5000
Public input:             threshold = 1000
Expected result:          eligible = true

Proving...
Proof generated.

Journal (public output) raw bytes: [ ... ]   <- short; only bool + threshold
PRIVACY: PASS — secret balance is NOT present in the journal.
CORRECTNESS: decoded -> eligible = true, threshold = 1000
CORRECTNESS: PASS
VERIFICATION: PASS

=== Summary ===
  Privacy (secret absent from journal): PASS
  Correctness (result matches):         PASS
  Verification (receipt valid):         PASS
```

### Try the leak (instructive)

In `methods/guest/src/main.rs` there is a commented line:

```rust
// env::commit(&private_balance);   // <-- THIS WOULD BREAK PRIVACY
```

Uncomment it, rebuild, and re-run. The host's forensic check will flip to
`PRIVACY: FAIL` because the secret now appears in the journal. This confirms the
test is real — it actually detects leakage.

---

## Wiring Layer 2 (LEZ shielded accounts)

This is the part to implement with your LP-0013 knowledge / the LEZ source you
have locally. The shape:

1. **Source the secret from a shielded account.** Instead of a hardcoded
   `private_balance`, read the value from a Logos shielded account
   (the same mechanism LP-0013 used for private balances).

2. **Bind the witness to the shielded commitment.** The guest should take, in
   addition to the private balance, the shielded account's commitment / opening,
   and assert that the private balance opens that commitment. This stops the
   prover substituting a fake value. (In LP-0013 terms: the nullifier/commitment
   machinery on `PrivacyPreservingTransaction`.)

3. **Run the predicate over the bound value** exactly as Layer 1 does — commit
   only the boolean + public params.

4. **Settle on Logos** (and later, per Experiment 3, wrap to Groth16 for Solana).

The exact LEZ types/functions (shielded account read, commitment opening,
private-transaction construction) are what you'll pull from LP-0013. The
load-bearing assertion to add in the guest is roughly:

```text
assert!( commitment == commit(private_balance, blinding) );
let is_eligible = private_balance >= threshold;
commit(is_eligible); commit(threshold);   // never commit balance or blinding
```

---

## Honest Status

| Aspect | Status |
|---|---|
| Privacy mechanic (secret absent from journal) | Implemented + testable (Layer 1) |
| Leak detection (test actually catches leaks) | Implemented (uncomment line) |
| Correctness + verification | Implemented |
| Shielded-account binding (anti-substitution) | **Needs LEZ wiring (Layer 2)** |
| End-to-end on-chain privacy on Logos | **Needs LEZ wiring (Layer 2)** |

Layer 1 is the honest, runnable proof of the mechanic. Layer 2 is where Logos
becomes irreplaceable, and it requires LEZ's privacy API — the part you know from
LP-0013 and can verify against the LEZ source you have locally.

---

## Files

```
exp2-private-witness/
├── Cargo.toml
├── rust-toolchain.toml
├── host/
│   ├── Cargo.toml
│   └── src/main.rs        privacy + correctness + verification checks
└── methods/
    ├── Cargo.toml
    ├── build.rs
    ├── src/lib.rs
    └── guest/
        ├── Cargo.toml
        └── src/main.rs    private-witness predicate (commit only public result)
```
