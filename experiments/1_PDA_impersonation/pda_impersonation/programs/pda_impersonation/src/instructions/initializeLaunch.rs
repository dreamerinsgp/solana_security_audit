use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount};
use anchor_spl::associated_token::AssociatedToken;
use crate::errors::LaunchpadError;
use crate::Launch;

const AVAILABLE_TOKENS: u64 = 1_000_000_000_000; // 1M tokens with 6 decimals

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct InitializeLaunchArgs {}

#[derive(Accounts)]
pub struct InitializeLaunch<'info> {
    #[account(
        init,
        payer = creator,
        space = 8 + std::mem::size_of::<Launch>(),
        seeds = [b"launch", token_mint.key().as_ref()],
        bump
    )]
    pub launch: Account<'info, Launch>,
    
    /// CHECK: This is the launch signer
    pub launch_signer: UncheckedAccount<'info>,
    
    #[account(
        associated_token::mint = token_mint,
        associated_token::authority = launch_signer
    )]
    pub token_vault: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub creator: Signer<'info>,
    
    #[account(
        mint::decimals = 6,
        mint::authority = launch_signer
    )]
    pub token_mint: Account<'info, Mint>,
    
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitializeLaunch<'info> {
    pub fn validate(&self, _args: &InitializeLaunchArgs) -> Result<()> {
        require_eq!(
            self.token_mint.supply,
            0,
            LaunchpadError::SupplyNonZero
        );
        require!(
            self.token_mint.freeze_authority.is_none(),
            LaunchpadError::FreezeAuthoritySet
        );
        Ok(())
    }

    pub fn handle(ctx: Context<Self>, _args: InitializeLaunchArgs) -> Result<()> {
        let (launch_signer, launch_signer_pda_bump) = Pubkey::find_program_address(
            &[b"launch_signer", ctx.accounts.launch.key().as_ref()],
            ctx.program_id,
        );

        //TODO: 
        ctx.accounts.launch.set_inner(Launch {
            launch_signer: launch_signer,
        });

        let launch_key = ctx.accounts.launch.key();

        let seeds = &[
            b"launch_signer",
            launch_key.as_ref(),
            &[launch_signer_pda_bump],
        ];
        let signer = &[&seeds[..]];

        // Mint total tokens to launch token vault
        token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.token_vault.to_account_info(),
                    authority: ctx.accounts.launch_signer.to_account_info(),
                },
                signer,
            ),
            AVAILABLE_TOKENS,
        )?;

        Ok(())
    }
}
