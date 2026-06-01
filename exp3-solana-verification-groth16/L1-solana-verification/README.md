# Experiment 3 (Half A) — Solana Settlement Seam

This proves the **settlement destination** of the "Confidential sBPF on Logos"
architecture: a Solana program verifying a RISC Zero Groth16 proof of a
confidential predicate, acting on the verified public result — with the secret
balance never on-chain.

It is built against the **real, audited** RISC Zero Solana verifier
(`boundless-xyz/risc0-solana`, v3.0.0), modeled directly on its `counter`
example. Verification is done the recommended way: a CPI into the **deployed
Verifier Router** (we do not reimplement verification).

---

## What this proves (and does not)

**Proves — the settlement seam:**
- A confidential-predicate proof verifies on Solana via the Verifier Router CPI.
- The on-chain program acts on the result (`eligible`) and records it.
- The secret balance never appears: the journal carries only `{ eligible, threshold }`.
- Verification is cheap (<200k compute units on Solana, per the verifier).

**Does NOT prove (honest scope):**
- This verifies a **standalone confidential-predicate guest** proof (the same
  privacy mechanic as Experiment 2 *Layer 1*, in Borsh form). It is **not** the
  LEZ privacy-circuit proof from Experiment 2 *Layer 2*.
- Bridging the two — making the LEZ shielded/commitment-bound proof itself
  Solana-verifiable — is the remaining architectural gap (see below).

---

## The two honest blockers

### 1. Groth16 proving hardware (the host step)

`ProverOpts::groth16()` requires **x86 + Docker**, or **Bonsai**. Apple Silicon
is unsupported for local Groth16 proving, even via Docker. On your MacBook Air:

```bash
export BONSAI_API_KEY=...     # request from RISC Zero
export BONSAI_API_URL=...
```

With Bonsai set, `default_prover()` routes proving remotely and the host runs
from your Mac. Without it, the proving step fails locally on arm64. (The
on-chain program itself builds and deploys fine on your Mac — only the *proof
generation* needs Bonsai/x86.)

### 2. The architectural gap (connecting to Experiment 2)

Experiment 2's moat proof is a proof of LEZ's **privacy-preserving circuit**
(commitment/nullifier binding). That is a different artifact from a standalone
RISC Zero guest receipt that you can `ProverOpts::groth16()`.

To make the *LEZ confidential result* Solana-verifiable, the privacy-circuit
proof (or a wrapper) must expose a succinct receipt that can be Groth16-wrapped,
with the result + commitment reference in its journal. LEZ's `execute_and_prove`
uses `ProverOpts::succinct()`, and succinct receipts are normally what get
STARK→SNARK wrapped — so a path *plausibly* exists, but whether LEZ's `Proof`
type exposes the underlying receipt is **unverified**. That is the next thing to
confirm in the LEZ source before this seam connects end-to-end to Experiment 2.

This Half A deliverable deliberately isolates and proves the **Solana side**
with a standalone guest, so that side is de-risked while the LEZ-bridge question
is resolved separately.

---

## Layout (mirrors the risc0-solana counter example)

```
cp-solana/
├── Anchor.toml
├── Cargo.toml                                   # workspace
├── shared/                                      # journal types (Borsh)
│   └── src/lib.rs                               # EligibilityResult / EligibilityInput
├── programs/confidential_predicate_verifier/
│   └── src/lib.rs                               # on-chain: CPI to Verifier Router
└── zkvm/
    ├── methods/                                 # builds guest -> PREDICATE_GUEST_ELF/_ID
    │   ├── build.rs
    │   ├── src/lib.rs
    │   └── guest/src/main.rs                    # confidential predicate guest
    └── host/src/main.rs                         # prove (Bonsai) + submit to Solana
```

---

## Run (local validator)

Prereqs: Rust, Solana tool suite, Anchor, Node/Yarn, and **either** Bonsai env
vars **or** an x86+Docker machine for proving.

```bash
# 1. Local validator
solana config set --url localhost
solana-test-validator -r        # separate terminal

# 2. Deploy the RISC Zero Verifier Router locally
#    (clone boundless-xyz/risc0-solana, then in its solana-verifier dir:)
cd solana-verifier
yarn install
anchor keys sync
INITIAL_OWNER=$(solana address) anchor build
yarn run client
yarn run deploy

# 3. Build + deploy THIS program
cd /path/to/cp-solana
anchor keys sync
anchor build
anchor deploy

# 4. Generate the proof + submit (needs Bonsai on Apple Silicon)
cd zkvm/host
export BONSAI_API_KEY=...  BONSAI_API_URL=...
RUST_LOG=info cargo run
```

Expected: the host prints the on-chain verified result
(`eligible=true, threshold=1000`) and confirms the private balance never
appeared on-chain. On a real deployment you can also point at a public
Verifier Router deployment instead of deploying your own (see RISC Zero's
verifier-router deployment list).

---

## Wiring notes / likely fixits

1. **verifier_router / groth_16_verifier crate names + tag.** The Cargo deps use
   git deps at tag `v3.0.0` with package names `verifier-router` and
   `groth-16-verifier`. Confirm the exact package names/paths in the
   boundless-xyz/risc0-solana v3.0.0 release; adjust if they differ (a local
   path dep to a clone is often simpler than git).
2. **`declare_id!` / program id.** Run `anchor keys sync` and replace the
   placeholder id in `lib.rs` + `Anchor.toml`.
3. **Borsh version.** Pinned to 0.10.3 to match Anchor; keep guest, shared,
   host, and program aligned.
4. **`encode_seal` import path.** Host uses `verifier_router::client::encode_seal`
   — confirm against the release.
5. **Generated guest constants.** `risc0-build` emits `PREDICATE_GUEST_ELF` /
   `PREDICATE_GUEST_ID` from the bin name `predicate_guest`; adjust if casing
   differs.

---

## Result framing for the pitch

> The confidential result settles on Solana: a RISC Zero Groth16 proof of the
> predicate is verified on-chain via the audited RISC Zero Verifier Router in
> under 200k compute units, and the program acts on the verified boolean — while
> the private balance never touches Solana. The confidential execution + the
> commitment binding live on Logos; Solana is the cheap verification and
> settlement layer.

(With the honest caveat that the LEZ-privacy-proof → Solana-Groth16 bridge is
the one remaining seam to close, per the architectural note above.)
