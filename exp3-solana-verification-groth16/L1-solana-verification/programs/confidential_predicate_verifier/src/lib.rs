// Confidential Predicate Verifier — on-chain Solana program.
//
// Verifies a RISC Zero Groth16 proof that a confidential predicate
// (`balance >= threshold`) held, WITHOUT the balance ever being on-chain.
// The proof is verified by CPI into the deployed RISC Zero Verifier Router
// (the recommended integration path — we do NOT reimplement verification).
//
// Modeled directly on the audited RISC Zero `solana-counter` example.

use anchor_lang::prelude::*;
use borsh::BorshDeserialize;
use shared::EligibilityResult;
use verifier_router::cpi::accounts::Verify;
use verifier_router::program::VerifierRouter as VerifierRouterProgram;
use verifier_router::state::{VerifierEntry, VerifierRouter};
use verifier_router::Seal;

// Replace with your deployed program id after `anchor keys sync`.
declare_id!("8jG5f7JKWgxei25ESgiHcg6i3c4wCRLQ7jrVdz6mxrv1");

#[program]
pub mod confidential_predicate_verifier {
    use anchor_lang::solana_program::hash::hashv;

    use super::*;

    /// Initialize: store the predicate guest's image ID so only proofs from the
    /// unmodified guest are accepted.
    pub fn initialize(ctx: Context<Initialize>, image_id: [u8; 32]) -> Result<()> {
        ctx.accounts.program_data.image_id = image_id;
        ctx.accounts.program_data.last_eligible = false;
        ctx.accounts.program_data.last_threshold = 0;
        Ok(())
    }

    /// Verify a confidential eligibility proof.
    ///
    /// `journal_outputs` is the Borsh-encoded `EligibilityResult` the guest
    /// committed. The balance is NOT in it — only the boolean + threshold.
    pub fn verify_eligibility(
        ctx: Context<VerifyEligibility>,
        seal: Seal,
        journal_outputs: Vec<u8>,
    ) -> Result<()> {
        // Decode the public result from the journal.
        let result: EligibilityResult = BorshDeserialize::try_from_slice(&journal_outputs)?;

        // Application-level condition: only accept proofs whose result is "eligible".
        // (A consumer program could instead simply record the boolean.)
        require!(result.eligible, PredicateErrors::NotEligible);

        // Journal digest = sha256 of the journal bytes.
        let journal_digest = hashv(&[journal_outputs.as_slice()]).to_bytes();

        // CPI into the Verifier Router to verify the Groth16 proof against our
        // stored image ID. If it returns Ok, the proof is valid.
        let cpi_accounts = Verify {
            router: ctx.accounts.router_account.to_account_info(),
            verifier_entry: ctx.accounts.verifier_entry.to_account_info(),
            verifier_program: ctx.accounts.verifier_program.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
        };
        let image_id = ctx.accounts.program_data.image_id;
        let cpi_ctx = CpiContext::new(ctx.accounts.router.to_account_info(), cpi_accounts);
        verifier_router::cpi::verify(cpi_ctx, seal, image_id, journal_digest).unwrap();

        // Verified. Record the result for downstream consumers.
        ctx.accounts.program_data.last_eligible = result.eligible;
        ctx.accounts.program_data.last_threshold = result.threshold;

        emit!(EligibilityVerified {
            by: ctx.accounts.prover.key(),
            eligible: result.eligible,
            threshold: result.threshold,
        });

        Ok(())
    }
}

#[account]
pub struct ProgramData {
    pub image_id: [u8; 32],
    pub last_eligible: bool,
    pub last_threshold: u64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        seeds = [b"data"],
        bump,
        space = 8 + 32 + 1 + 8 // discriminator + image_id + bool + u64
    )]
    pub program_data: Account<'info, ProgramData>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(seal: Seal)]
pub struct VerifyEligibility<'info> {
    #[account(mut, seeds = [b"data"], bump)]
    pub program_data: Account<'info, ProgramData>,

    // The deployed RISC Zero Verifier Router program.
    pub router: Program<'info, VerifierRouterProgram>,

    // The router state account.
    pub router_account: Account<'info, VerifierRouter>,

    // PDA mapping the seal's selector to the concrete verifier.
    #[account(
        seeds = [b"verifier", seal.selector.as_ref()],
        bump,
        seeds::program = verifier_router::ID,
    )]
    pub verifier_entry: Account<'info, VerifierEntry>,

    pub prover: Signer<'info>,

    /// The Groth16 verifier program; checks handled by the router.
    /// CHECK: validated by the router program.
    pub verifier_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum PredicateErrors {
    #[msg("Predicate result is not eligible")]
    NotEligible,
}

#[event]
pub struct EligibilityVerified {
    by: Pubkey,
    eligible: bool,
    threshold: u64,
}
