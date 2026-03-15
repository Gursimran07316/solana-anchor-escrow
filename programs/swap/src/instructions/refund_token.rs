use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked},
};

use crate::state::Offer;
use crate::transfer_tokens;

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct RefundToken<'info> {
    #[account(mut)] 
    pub offerer: Signer<'info>,

    #[account(mint::token_program = token_program)]
    pub mint_offered: InterfaceAccount<'info, Mint>,

   

    #[account(mut,
         associated_token::mint = mint_offered,
         associated_token::authority = offerer,
        associated_token::token_program = token_program)]
    pub offerer_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        close = offerer,
        seeds = [b"offer", offerer.key().as_ref(),id.to_le_bytes().as_ref()],
        bump
    )]
    pub offer: Account<'info, Offer>,

    #[account(mut,
        associated_token::mint = mint_offered,
        associated_token::authority = offer,
        associated_token::token_program = token_program)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>, 
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn send_tokens_back(ctx: &Context<RefundToken>) -> Result<()> {
    let seeds: &[&[u8]] = &[b"offer", ctx.accounts.offerer.key.as_ref(),&ctx.accounts.offer.id.to_le_bytes()[..], &[ctx.accounts.offer.bump]];
    let signer = &[&seeds[..]];
    let tranfer_token_options = TransferChecked {
        from: ctx.accounts.vault.to_account_info(),
        mint: ctx.accounts.mint_offered.to_account_info(),
        to: ctx.accounts.offerer_token_account.to_account_info(),
        authority: ctx.accounts.offer.to_account_info(),
    };
    let cpi_context = CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), tranfer_token_options, signer);
    transfer_checked(cpi_context, ctx.accounts.vault.amount, ctx.accounts.mint_offered.decimals)?;

 
    Ok(())
    
}



