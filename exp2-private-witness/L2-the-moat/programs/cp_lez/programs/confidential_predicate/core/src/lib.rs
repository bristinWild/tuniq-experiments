//! Core data structures for the Confidential Predicate program.
//!
//! Minimal standalone LEZ program: reads the balance of a (possibly SHIELDED)
//! account and evaluates a predicate over it, emitting ONLY a public boolean
//! statement (via assert) — never the balance itself.

use serde::{Deserialize, Serialize};

/// Instruction type for the Confidential Predicate program.
#[derive(Serialize, Deserialize)]
pub enum Instruction {
    /// Evaluate `account.balance >= threshold` over the single input account.
    /// Panics (=> proof fails) if the predicate does not hold. The balance is
    /// never revealed.
    ///
    /// Required accounts: `[subject]` — read-only.
    CheckBalanceOverThreshold { threshold: u128 },
}
