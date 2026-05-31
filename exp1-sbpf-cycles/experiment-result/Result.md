# Experiment 1 — Results: sBPF Interpreter Overhead Inside RISC Zero

**Status: PASS** — Interpreting small confidential sBPF programs is economically viable.

This document records the outcome of Experiment 1 for the *Confidential sBPF on
Logos* project. The goal was to answer one load-bearing question before
committing to the sBPF-interpreter direction:

> How expensive is it to interpret one sBPF instruction inside the RISC Zero
> zkVM, and is that cost survivable for small confidential predicates?

The answer is yes.

---

## Headline Numbers

| Metric | Value |
|---|---|
| Per-instruction cost (realistic opcode mix) | **314 cycles / sBPF instruction** |
| Per-instruction cost (ADD-only floor, 1a) | 307 cycles / sBPF instruction |
| Fixed overhead (setup, I/O, halt) | ~4,672 cycles |
| 100-instruction confidential predicate | ~36,000 cycles |
| **Real proving time (100-insn predicate)** | **9.39 seconds** |
| Verification time | **12 ms** |
| Machine throughput (unaccelerated laptop CPU) | ~3,978 cycles/sec |

Hardware: Apple MacBook Air (CPU prover, no GPU/hardware acceleration).
Toolchain: RISC Zero `risc0-zkvm` / `r0vm` 3.0.

---

## Methodology

1. Implemented a minimal sBPF interpreter as a RISC Zero **guest** program.
2. Ran two variants:
   - **1a (floor):** programs of pure `ADD` instructions.
   - **1b (realistic):** a mixed workload using the opcodes a real predicate
     uses — memory load (`LDX`), store (`STX`), register compare (`SUB`),
     conditional branch (`JGT`), arithmetic, and `MOV`.
3. For each program length, measured total zkVM cycles via the **executor**
   (cycle counting without full proof generation).
4. Fit a line `cycles ≈ fixed_overhead + per_insn × N` to separate fixed
   setup cost from the marginal per-instruction cost.
5. Ran **one real `prove()`** at 100 instructions to convert cycles into
   actual wall-clock proving time and measured machine throughput.

Cycle count is the dominant driver of zkVM proving cost, so per-instruction
cycles is the correct viability signal.

---

## Raw Data (realistic mixed workload, 1b)

| sBPF instructions | total cycles | cycles/insn (avg) |
|---|---|---|
| 14 | 9,074 | 648.1 |
| 54 | 21,650 | 400.9 |
| 104 | 37,370 | 359.3 |
| 204 | 68,810 | 337.3 |
| 404 | 131,690 | 326.0 |
| 804 | 257,450 | 320.2 |

**Linear fit:** `cycles ≈ 4,672 + 314.4 × (sBPF instructions)`

The average cycles/insn converges toward the marginal cost (~314) as programs
grow — the high values at small sizes are the fixed ~4,672-cycle overhead being
amortized. The marginal cost of each additional instruction is stable.

---

## Interpretation

**1. Per-instruction cost is low and stable (~314 cycles).**
The realistic opcode mix (memory, branches, compares) came in at 314 cycles/insn
— barely above the pure-ADD floor of 307. This means the dominant cost is the
interpreter's fetch-decode-dispatch loop itself, which is roughly constant
regardless of which opcode executes. Adding realistic opcodes did not blow up
the cost.

**2. Realistic predicates are single-segment proofs.**
A 100-instruction predicate is ~36,000 cycles — comfortably within a single
RISC Zero proving segment (2^16 = 65,536 cycles). Single-segment proofs are the
cheapest category, confirming small confidential predicates sit in the
economical zone.

**3. Proving is practical even on the worst hardware.**
9.39 seconds on an unaccelerated laptop CPU is the pessimistic floor. The
machine throughput (~3,978 cycles/sec) reflects CPU-only proving with no GPU or
hardware acceleration. With Metal GPU, CUDA, or a proving service (e.g. Bonsai),
throughput rises by 10–100x, bringing proving time to seconds or sub-second.

**4. Verification is near-instant (12 ms).**
Fast verification matters for the Solana settlement path: once the proof is
wrapped to Groth16, it is cheap enough for on-chain verification.

---

## Caveats

1. **No syscalls measured.** The moment a predicate calls a crypto syscall
   (`sol_sha256`, signature verification), cost rises sharply — unless routed to
   a RISC Zero accelerator. Accelerators specifically address this and are a
   Stage 2 item.
2. **Throughput number is laptop-CPU-slow.** Cite the *proving time* (9.4s) and
   note it drops with acceleration. Do not cite the raw 3,978 cycles/sec
   throughput as a headline — it understates real-world performance.
3. **Scope is confirmed, not removed.** These economics hold for *small*
   confidential predicates (tens to low-hundreds of instructions). Large
   business-logic-heavy programs remain impractical to interpret and are
   intentionally out of scope.
4. **This experiment uses plain RISC Zero.** Interpreter overhead is identical
   whether or not the zkVM is wrapped by Logos, so it is measurable without
   LEZ-specific tooling. The Logos-specific privacy guarantee is the subject of
   Experiment 2.

---

## Pitch-Ready Statement

> A confidential Solana predicate proves in under 10 seconds on an unaccelerated
> laptop — seconds or less with GPU or a proving service — and verifies in 12
> milliseconds. Interpreter overhead is a stable ~314 zkVM cycles per
> instruction, making small confidential programs economically practical today.

---

## Verdict

Experiment 1 is a **clear pass**. The interpreter overhead — the cost we worried
might be fundamentally prohibitive — is not the blocker:

- Cheap, stable cycles (~314/instruction)
- Single-segment proofs for realistic predicate sizes
- Practical proving time even on the slowest hardware
- Near-instant verification

The sBPF-interpreter direction is viable for the confidential-predicate use
case it was scoped to.

---

## Next Steps

| Experiment | Question | Status |
|---|---|---|
| **1 — Interpreter overhead** | Is interpreting small sBPF survivable? | **PASS** |
| **2 — Private witness (the moat)** | Can a Logos shielded value be a private input, proven over, never leaked to the journal/on-chain? | Pending |
| **3 — Groth16 on Solana (settlement)** | Can LEZ emit a Groth16 proof that Solana verifies via `alt_bn128`? | Pending |

Experiment 2 is the most important for the pitch — it is what makes Logos
irreplaceable, since vanilla RISC Zero cannot provide an on-chain privacy
guarantee. It builds directly on the LP-0013 shielded-account work.