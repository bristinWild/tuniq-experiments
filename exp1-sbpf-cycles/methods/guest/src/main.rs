//! Experiment 1b guest: realistic sBPF interpreter.
//!
//! Adds the opcodes a real confidential predicate actually uses:
//!   - memory load / store (LDX / STX) against a memory region
//!   - register compare via subtract
//!   - conditional branch (JNE / JGT) -- control flow
//!   - the arithmetic + mov from before
//!
//! This gives a realistic per-instruction cost rather than the
//! ADD-immediate floor. Memory ops and branches are the expensive,
//! representative instructions in real programs.

use risc0_zkvm::guest::env;

// arithmetic / mov
const OP_MOV_IMM: u8 = 0xB7;
const OP_MOV_REG: u8 = 0xBF;
const OP_ADD_IMM: u8 = 0x07;
const OP_ADD_REG: u8 = 0x0F;
const OP_SUB_REG: u8 = 0x1F;
// memory (64-bit word load/store) -- offsets index a u64 memory array
const OP_LDX: u8 = 0x79; // dst = mem[src_reg + offset]
const OP_STX: u8 = 0x7B; // mem[dst_reg + offset] = src
                         // control flow
const OP_JNE: u8 = 0x55; // if dst != imm: pc += offset
const OP_JGT: u8 = 0x25; // if dst >  imm: pc += offset
const OP_JA: u8 = 0x05; // pc += offset (unconditional)
const OP_EXIT: u8 = 0x95;

const MEM_WORDS: usize = 256;

#[inline(always)]
fn run(program: &[u64]) -> u64 {
    let mut regs: [u64; 11] = [0u64; 11];
    let mut mem: [u64; MEM_WORDS] = [0u64; MEM_WORDS];
    let mut pc: usize = 0;

    loop {
        let word = program[pc];
        pc += 1;

        let opcode = (word & 0xFF) as u8;
        let dst = ((word >> 8) & 0x0F) as usize;
        let src = ((word >> 12) & 0x0F) as usize;
        let offset = ((word >> 16) & 0xFFFF) as u16 as i16 as i64;
        let imm = ((word >> 32) as u32 as i32) as i64;

        match opcode {
            OP_MOV_IMM => regs[dst] = imm as u64,
            OP_MOV_REG => regs[dst] = regs[src],
            OP_ADD_IMM => regs[dst] = regs[dst].wrapping_add(imm as u64),
            OP_ADD_REG => regs[dst] = regs[dst].wrapping_add(regs[src]),
            OP_SUB_REG => regs[dst] = regs[dst].wrapping_sub(regs[src]),
            OP_LDX => {
                let addr = (regs[src] as i64 + offset) as usize % MEM_WORDS;
                regs[dst] = mem[addr];
            }
            OP_STX => {
                let addr = (regs[dst] as i64 + offset) as usize % MEM_WORDS;
                mem[addr] = regs[src];
            }
            OP_JNE => {
                if regs[dst] != imm as u64 {
                    pc = (pc as i64 + offset) as usize;
                }
            }
            OP_JGT => {
                if regs[dst] > imm as u64 {
                    pc = (pc as i64 + offset) as usize;
                }
            }
            OP_JA => {
                pc = (pc as i64 + offset) as usize;
            }
            OP_EXIT => return regs[0],
            _ => return u64::MAX,
        }
    }
}

fn main() {
    let n_words: u32 = env::read();
    let mut program: Vec<u64> = Vec::with_capacity(n_words as usize);
    for _ in 0..n_words {
        let w: u64 = env::read();
        program.push(w);
    }
    let result = run(&program);
    env::commit(&result);
}
