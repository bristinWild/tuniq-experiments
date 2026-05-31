//! Minimal sBPF interpreter — the smallest possible subset that can run
//! an "add two numbers" program. This is deliberately tiny: the point of
//! Experiment 1 is to measure the *per-instruction interpreter overhead*
//! inside the RISC Zero zkVM, not to be a faithful Solana VM.
//!
//! sBPF is a 64-bit register machine with 11 registers (r0-r10) and
//! 64-bit instructions. We implement just enough opcodes to add two
//! numbers and return.
//!
//! Instruction encoding (sBPF, little-endian, 64 bits per instruction):
//!   bits  [0:8)   opcode
//!   bits  [8:12)  dst register
//!   bits  [12:16) src register
//!   bits  [16:32) offset (signed)
//!   bits  [32:64) immediate (signed 32-bit)
//!
//! Opcodes we support (a tiny subset):
//!   MOV_IMM  (0xB7): dst = imm
//!   MOV_REG  (0xBF): dst = src
//!   ADD_IMM  (0x07): dst = dst + imm
//!   ADD_REG  (0x0F): dst = dst + src
//!   EXIT     (0x95): halt; return value is in r0
//!
//! These match the real sBPF opcode bytes so the interpreter structure
//! is representative of the genuine fetch-decode-dispatch cost.

#![no_std]

pub const OP_MOV_IMM: u8 = 0xB7;
pub const OP_MOV_REG: u8 = 0xBF;
pub const OP_ADD_IMM: u8 = 0x07;
pub const OP_ADD_REG: u8 = 0x0F;
pub const OP_EXIT: u8 = 0x95;

/// A single decoded sBPF instruction.
struct Insn {
    opcode: u8,
    dst: usize,
    src: usize,
    imm: i64,
}

/// Decode one 64-bit little-endian sBPF instruction word.
#[inline(always)]
fn decode(word: u64) -> Insn {
    let opcode = (word & 0xFF) as u8;
    let dst = ((word >> 8) & 0x0F) as usize;
    let src = ((word >> 12) & 0x0F) as usize;
    // immediate is the high 32 bits, sign-extended from i32
    let imm = ((word >> 32) as u32 as i32) as i64;
    Insn { opcode, dst, src, imm }
}

/// Run an sBPF program (slice of 64-bit instruction words).
/// Returns the value of r0 at EXIT.
///
/// This is the fetch-decode-execute loop whose per-instruction cost
/// Experiment 1 measures.
pub fn run(program: &[u64]) -> u64 {
    let mut regs: [u64; 11] = [0u64; 11];
    let mut pc: usize = 0;

    loop {
        // FETCH
        let word = program[pc];
        pc += 1;

        // DECODE
        let insn = decode(word);

        // EXECUTE (DISPATCH)
        match insn.opcode {
            OP_MOV_IMM => {
                regs[insn.dst] = insn.imm as u64;
            }
            OP_MOV_REG => {
                regs[insn.dst] = regs[insn.src];
            }
            OP_ADD_IMM => {
                regs[insn.dst] = regs[insn.dst].wrapping_add(insn.imm as u64);
            }
            OP_ADD_REG => {
                regs[insn.dst] = regs[insn.dst].wrapping_add(regs[insn.src]);
            }
            OP_EXIT => {
                return regs[0];
            }
            _ => {
                // Unknown opcode — in a real VM this would be a fault.
                return u64::MAX;
            }
        }
    }
}

/// Encode one instruction into a 64-bit word (helper for building programs).
pub const fn encode(opcode: u8, dst: u8, src: u8, imm: i32) -> u64 {
    (opcode as u64)
        | ((dst as u64 & 0x0F) << 8)
        | ((src as u64 & 0x0F) << 12)
        | ((imm as u32 as u64) << 32)
}

/// Build the canonical "add two numbers" program:
///   r1 = a
///   r2 = b
///   r0 = r1
///   r0 = r0 + r2
///   exit         (r0 = a + b)
pub fn add_two_numbers_program(a: i32, b: i32) -> [u64; 5] {
    [
        encode(OP_MOV_IMM, 1, 0, a), // r1 = a
        encode(OP_MOV_IMM, 2, 0, b), // r2 = b
        encode(OP_MOV_REG, 0, 1, 0), // r0 = r1
        encode(OP_ADD_REG, 0, 2, 0), // r0 = r0 + r2
        encode(OP_EXIT, 0, 0, 0),    // exit
    ]
}
