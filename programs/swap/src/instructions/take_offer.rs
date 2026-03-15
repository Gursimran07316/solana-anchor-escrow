use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,},
};

use crate::transfer_tokens;
use crate::state::Offer;

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct TakeOffer<'info> {
    #[account(mut)] 
    pub taker: Signer<'info>,

    #[account(mut)]
    pub maker:SystemAccount<'info>,

    #[account(mint::token_program = token_program)]
    pub offered_mint: InterfaceAccount<'info, Mint>,

     #[account(mint::token_program = token_program)]
    pub desired_mint: InterfaceAccount<'info, Mint>,

    #[account(init_if_needed,
        payer = taker,
         associated_token::mint = offered_mint,
         associated_token::authority = taker,
        associated_token::token_program = token_program)]
    pub taker_token_account_offered: Box<InterfaceAccount<'info, TokenAccount>>,

        #[account(mut,
         associated_token::mint = desired_mint,
         associated_token::authority = taker,
        associated_token::token_program = token_program)]
    pub taker_token_account_desired: Box<InterfaceAccount<'info, TokenAccount>>,

        #[account(init_if_needed,
            payer = taker,
         associated_token::mint = desired_mint,
         associated_token::authority = maker,
        associated_token::token_program = token_program)]
    pub maker_token_account_desired: Box<InterfaceAccount<'info, TokenAccount>>,

       #[account(
        mut,
        close = maker,
        has_one=desired_mint,
        has_one=offered_mint,
        seeds = [b"offer", maker.key().as_ref(),id.to_le_bytes().as_ref()],
        bump=offer.bump
    )]
    pub offer: Account<'info, Offer>,


    #[account(mut,
        associated_token::mint = offered_mint,
        associated_token::authority = offer,
        associated_token::token_program = token_program)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>, 
    pub associated_token_program: Program<'info, AssociatedToken>,
}
pub fn send_tokens_to_maker(ctx: &Context<TakeOffer>, _token_a_taken_amount: u64) -> Result<()> {


     transfer_tokens(
        &ctx.accounts.taker_token_account_desired,
        &ctx.accounts.maker_token_account_desired,
        &ctx.accounts.offer.desired_amount,
        &ctx.accounts.desired_mint,
        &ctx.accounts.taker,
        &ctx.accounts.token_program
    )?;


    Ok(())
    
}

pub fn send_tokens_to_taker(ctx: &Context<TakeOffer>) -> Result<()> {

    let seeds: &[&[u8]] = &[b"offer", ctx.accounts.maker.key.as_ref(),&ctx.accounts.offer.id.to_le_bytes()[..], &[ctx.accounts.offer.bump]];
    let signer = &[&seeds[..]];
    let tranfer_token_options = TransferChecked {
        from: ctx.accounts.vault.to_account_info(),
        mint: ctx.accounts.offered_mint.to_account_info(),
        to: ctx.accounts.taker_token_account_offered.to_account_info(),
        authority: ctx.accounts.offer.to_account_info(),
    };
    let cpi_context = CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), tranfer_token_options, signer);
    transfer_checked(cpi_context, ctx.accounts.vault.amount, ctx.accounts.offered_mint.decimals)?;


    Ok(())
    
}