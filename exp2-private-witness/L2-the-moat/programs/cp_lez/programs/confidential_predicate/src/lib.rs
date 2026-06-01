//! Confidential Predicate program (host-side crate).
//!
//! Execution logic lives in `check.rs`; the guest binary
//! (`methods/guest/src/bin/confidential_predicate.rs`) wraps it via SPEL.

pub mod check;

pub use confidential_predicate_core::Instruction;
