use anchor_lang::prelude::*;
#[account]
pub struct Offer {
    pub id: u64,
    pub offerer: Pubkey,
    pub offered_mint: Pubkey,
    pub desired_mint: Pubkey,
    pub desired_amount: u64,
    pub bump: u8,
}