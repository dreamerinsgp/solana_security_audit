use anchor_lang::prelude::*;

pub mod instructions;
pub mod errors;

pub use instructions::*;
pub use errors::*;

declare_id!("2JPV3vUoKG9GCpApq2Dh5A5h7Cogs1Nh4cpBBnQaLEg2");

#[program]
pub mod pda_impersonation {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn initialize_launch(
        ctx: Context<InitializeLaunch>,
        args: InitializeLaunchArgs,
    ) -> Result<()> {
        ctx.accounts.validate(&args)?;
        InitializeLaunch::handle(ctx, args)
    }
}

#[derive(Accounts)]
pub struct Initialize {}

#[account]
pub struct Launch {
    pub launch_signer: Pubkey,
}
