# Experiment 1 — sBPF Interpreter Overhead (the viability number)

This measures **how many RISC Zero zkVM cycles it costs to interpret one sBPF
instruction**. That single number decides whether interpreting confidential
Solana programs (the "Confidential sBPF on Logos" idea) is economically
survivable.

Cycle count is the dominant driver of zkVM proving cost. If interpreting one
sBPF instruction costs a handful of cycles, the idea is viable for small
programs. If it costs thousands, the idea needs compilation (not
interpretation) or a much narrower scope.

## What it does

1. Builds a minimal sBPF interpreter and runs it **inside the RISC Zero zkVM**
   as a guest program.
2. Feeds it sBPF programs of increasing length (1, 10, 50, 100, 200, 400, 800
   instructions).
3. Reads the executor's total cycle count for each.
4. Fits a line `cycles ≈ fixed_overhead + per_insn × N` to separate:
   - **fixed overhead** (setup, I/O, halt), and
   - **per-instruction cost** (the number that matters).
5. Extrapolates to a 100-instruction confidential predicate and prints an
   order-of-magnitude proving-time bracket.

It uses the **executor** (cycle counting), not the full prover, so it runs in
seconds. Cycle count is what proving cost scales with, so this is the right
viability signal.

## Prerequisites

You need the RISC Zero toolchain (the same one you used for LP-0013):

```bash
curl -L https://risczero.com/install | bash
rzup install
```

## Run

```bash
cd exp1-sbpf-cycles
cargo run --release -p host
```

(First build compiles the guest to the `riscv32im-risc0-zkvm-elf` target; this
takes a few minutes once.)

## Reading the result

The key line is:

```
Per-instruction cost (slope): X cycles / sBPF instruction
```

Verdict guide:

| per-insn cycles | meaning |
|---|---|
| `< ~200` | mild overhead — scope can be generous |
| `~200–1000` | workable for small confidential predicates |
| `> ~1000` | heavy — keep programs tiny or consider compilation (JIT/AOT) |

The extrapolation line estimates a 100-instruction predicate and a proving-time
bracket. The bracket uses rough public proving-throughput numbers
(100k–1M cycles/sec on CPU); **replace these with your own measured rate** for a
real estimate — see below.

## Optional: a REAL proving-time number

The executor gives cycles, not wall-clock proving time. To get a real number,
add a one-shot prove at a single size. In `host/src/main.rs`, after the
measurement loop, add:

```rust
use risc0_zkvm::default_prover;
use std::time::Instant;

let prog = build_program(100);
let mut b = ExecutorEnv::builder();
b.write(&(prog.len() as u32)).unwrap();
for &w in &prog { b.write(&w).unwrap(); }
let env = b.build().unwrap();

let t = Instant::now();
let prover = default_prover();
let receipt = prover.prove(env, SBPF_INTERP_ELF).unwrap().receipt;
println!("prove() for 100-insn program took {:?}", t.elapsed());
receipt.verify(SBPF_INTERP_ID).unwrap();
```

Then `cargo run --release -p host` again. Dividing cycles by the measured
proving time gives your machine's true cycles/sec, which makes the
extrapolation accurate.

## What this does and does not tell you

- **Does:** the per-instruction interpreter overhead — the load-bearing cost of
  the whole sBPF direction. This is the same whether or not the zkVM is wrapped
  by Logos, so it's measurable with plain RISC Zero.
- **Does not:** anything about the privacy moat (Experiment 2) or Solana Groth16
  settlement (Experiment 3). Those come next, and only matter if this number
  clears the bar.

## Files

```
exp1-sbpf-cycles/
├── Cargo.toml              workspace
├── rust-toolchain.toml     stable pin
├── sbpf_mini.rs            documented standalone copy of the interpreter
├── host/
│   ├── Cargo.toml
│   └── src/main.rs         experiment driver (measurement + regression)
└── methods/
    ├── Cargo.toml
    ├── build.rs            risc0-build
    ├── src/lib.rs          generated ELF + image ID
    └── guest/
        ├── Cargo.toml
        └── src/main.rs     sBPF interpreter running inside the zkVM
```
