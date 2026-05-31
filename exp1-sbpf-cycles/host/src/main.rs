//! Experiment 1b -- Realistic interpreter overhead + real proving time.
//!
//! Two upgrades over 1a:
//!   1. The workload now mixes the opcodes a real confidential predicate uses
//!      (load, store, compare/sub, conditional branch), not just ADD. This
//!      gives a realistic per-instruction cost.
//!   2. After the cycle-count regression, it runs ONE real prove() and times
//!      it, converting cycles into wall-clock proving time on your machine.

use methods::{SBPF_INTERP_ELF, SBPF_INTERP_ID};
use risc0_zkvm::{default_executor, default_prover, ExecutorEnv};
use std::time::Instant;

// opcodes (must match guest)
const OP_MOV_IMM: u8 = 0xB7;
const OP_ADD_IMM: u8 = 0x07;
const OP_SUB_REG: u8 = 0x1F;
const OP_LDX: u8 = 0x79;
const OP_STX: u8 = 0x7B;
const OP_JGT: u8 = 0x25;
const OP_EXIT: u8 = 0x95;

const fn encode(opcode: u8, dst: u8, src: u8, offset: i16, imm: i32) -> u64 {
    (opcode as u64)
        | ((dst as u64 & 0x0F) << 8)
        | ((src as u64 & 0x0F) << 12)
        | ((offset as u16 as u64) << 16)
        | ((imm as u32 as u64) << 32)
}

/// Build a realistic mixed workload of approximately `target_insns`
/// instructions. Each "unit" is a 5-instruction block that:
///   STX  mem[r0] = r1     (store)
///   LDX  r2 = mem[r0]     (load)
///   SUB  r2 = r2 - r1     (compare-ish)
///   ADD  r0 = r0 + 1      (advance index)
///   JGT  if r0 > big: +0  (branch, never taken -> falls through)
/// This mixes memory, arithmetic, and control flow like a real predicate.
fn build_mixed_program(target_insns: usize) -> Vec<u64> {
    let mut prog = Vec::with_capacity(target_insns + 8);
    // setup
    prog.push(encode(OP_MOV_IMM, 0, 0, 0, 0)); // r0 = 0 (index)
    prog.push(encode(OP_MOV_IMM, 1, 0, 0, 7)); // r1 = 7 (value)

    let units = target_insns / 5;
    for _ in 0..units {
        prog.push(encode(OP_STX, 0, 1, 0, 0)); // mem[r0] = r1
        prog.push(encode(OP_LDX, 2, 0, 0, 0)); // r2 = mem[r0]
        prog.push(encode(OP_SUB_REG, 2, 1, 0, 0)); // r2 = r2 - r1
        prog.push(encode(OP_ADD_IMM, 0, 0, 0, 1)); // r0 += 1  (stays in 0..255 via guest modulo on mem only)
        prog.push(encode(OP_JGT, 0, 0, 0, 1_000_000)); // if r0 > 1e6 (never) skip next; offset 0 = fall through
    }

    // keep index bounded so memory addr stays valid-ish (guest mods MEM_WORDS anyway)
    prog.push(encode(OP_MOV_IMM, 0, 0, 0, 0)); // r0 = 0 -> exit value 0
    prog.push(encode(OP_EXIT, 0, 0, 0, 0));
    prog
}

fn measure_cycles(program: &[u64]) -> u64 {
    let mut builder = ExecutorEnv::builder();
    builder.write(&(program.len() as u32)).unwrap();
    for &w in program {
        builder.write(&w).unwrap();
    }
    let env = builder.build().unwrap();
    let exec = default_executor();
    let session = exec.execute(env, SBPF_INTERP_ELF).unwrap();
    session.cycles()
}

fn main() {
    println!("=== Experiment 1b: REALISTIC sBPF interpreter overhead + real proving time ===\n");
    println!("Workload mixes: load, store, sub/compare, add, conditional branch\n");

    let sizes = [10usize, 50, 100, 200, 400, 800];
    let mut samples: Vec<(f64, f64)> = Vec::new();

    println!(
        "{:>10} | {:>14} | {:>16}",
        "sBPF insns", "total cycles", "cycles/insn (avg)"
    );
    println!("{}", "-".repeat(48));

    for &n in &sizes {
        let prog = build_mixed_program(n);
        let total_insns = prog.len();
        let cycles = measure_cycles(&prog);
        let per = cycles as f64 / total_insns as f64;
        println!("{:>10} | {:>14} | {:>16.1}", total_insns, cycles, per);
        samples.push((total_insns as f64, cycles as f64));
    }

    let (a, b) = linear_fit(&samples);
    println!(
        "\n--- Linear fit: cycles ~= {:.1} + {:.1} x (sBPF instructions) ---",
        a, b
    );
    println!("  Fixed overhead (intercept): {:.0} cycles", a);
    println!(
        "  Per-instruction cost (slope): {:.1} cycles / sBPF instruction (REALISTIC mix)",
        b
    );

    let predicate_insns = 100.0;
    let est = a + b * predicate_insns;
    println!("\n--- Extrapolation: 100-instruction confidential predicate ---");
    println!("  Estimated cycles: {:.0}", est);

    // ---- REAL proving time ----
    println!("\n--- Real proving measurement (100-instruction predicate) ---");
    let prog = build_mixed_program(100);
    let mut builder = ExecutorEnv::builder();
    builder.write(&(prog.len() as u32)).unwrap();
    for &w in &prog {
        builder.write(&w).unwrap();
    }
    let env = builder.build().unwrap();

    println!("  Proving... (this is the slow part, generating a real STARK)");
    let t = Instant::now();
    let prover = default_prover();
    let prove_info = prover.prove(env, SBPF_INTERP_ELF).unwrap();
    let elapsed = t.elapsed();
    let receipt = prove_info.receipt;

    println!("  prove() wall-clock: {:.2?}", elapsed);

    // verify to be sure the proof is real
    let tv = Instant::now();
    receipt.verify(SBPF_INTERP_ID).unwrap();
    println!("  verify() wall-clock: {:.2?}", tv.elapsed());

    // derive real throughput
    let measured_cycles = measure_cycles(&prog) as f64;
    let secs = elapsed.as_secs_f64();
    if secs > 0.0 {
        println!("  measured cycles: {:.0}", measured_cycles);
        println!(
            "  REAL proving throughput: {:.0} cycles/sec on this machine",
            measured_cycles / secs
        );
    }

    println!("\n--- Verdict guide ---");
    println!("  per-insn < ~200   -> mild");
    println!("  per-insn 200-1000 -> workable for small confidential predicates");
    println!("  per-insn > ~1000  -> heavy");
}

fn linear_fit(pts: &[(f64, f64)]) -> (f64, f64) {
    let n = pts.len() as f64;
    let sx: f64 = pts.iter().map(|p| p.0).sum();
    let sy: f64 = pts.iter().map(|p| p.1).sum();
    let sxx: f64 = pts.iter().map(|p| p.0 * p.0).sum();
    let sxy: f64 = pts.iter().map(|p| p.0 * p.1).sum();
    let b = (n * sxy - sx * sy) / (n * sxx - sx * sx);
    let a = (sy - b * sx) / n;
    (a, b)
}
