use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::state::Offer;
use crate::transfer_tokens;

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct MakeOffer<'info> {
    #[account(mut)] 
    pub offerer: Signer<'info>,

    #[account(mint::token_program = token_program)]
    pub mint_offered: InterfaceAccount<'info, Mint>,

     #[account(mint::token_program = token_program)]
    pub mint_desired: InterfaceAccount<'info, Mint>,

    #[account(mut,
         associated_token::mint = mint_offered,
         associated_token::authority = offerer,
        associated_token::token_program = token_program)]
    pub offerer_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init,
        payer = offerer,
        space = 8 + std::mem::size_of::<Offer>(),
        seeds = [b"offer", offerer.key().as_ref(),id.to_le_bytes().as_ref()],
        bump
    )]
    pub offer: Account<'info, Offer>,

    #[account(init,
        payer = offerer,
        associated_token::mint = mint_offered,
        associated_token::authority = offer,
        associated_token::token_program = token_program)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>, 
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn send_offer_to_vault(ctx: &Context<MakeOffer>,token_a_offered_amount: u64,) -> Result<()> {
    transfer_tokens(
        &ctx.accounts.offerer_token_account,
        &ctx.accounts.vault,
        &token_a_offered_amount,
        &ctx.accounts.mint_offered,
        &ctx.accounts.offerer,
        &ctx.accounts.token_program
    )?;
    Ok(())
    
}
pub fn save_offer_details(context: Context<MakeOffer>,id: u64,token_b_wanted_amount: u64) -> Result<()> {
        context.accounts.offer.set_inner(Offer {
        id,
        offerer: context.accounts.offerer.key(),
        offered_mint: context.accounts.mint_offered.key(),
        desired_mint: context.accounts.mint_desired.key(),
        desired_amount: token_b_wanted_amount,
        bump: context.bumps.offer,
    });

    Ok(())
}


