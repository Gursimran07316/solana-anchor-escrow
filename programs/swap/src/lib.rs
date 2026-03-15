pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;
use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("aPWbcQJT6jWQvLSgW6SpKoGWCaU1BwaYtfwo6P6kZXL");

#[program]
pub mod swap {
    use super::*;

    pub fn make_offer(context: Context<MakeOffer>,id: u64,token_a_offered_amount: u64,token_b_wanted_amount: u64) -> Result<()> {
        make_offer::send_offer_to_vault(&context, token_a_offered_amount)?;
        make_offer::save_offer_details(context, id, token_b_wanted_amount)?;

        Ok(())
    }
    pub fn take_offer(context: Context<TakeOffer>,id: u64,token_a_taken_amount: u64) -> Result<()> {
        take_offer::send_tokens_to_maker(&context, token_a_taken_amount)?;
        take_offer::send_tokens_to_taker(&context)?;
  

        Ok(())
    }
    pub fn refund_token(context: Context<RefundToken>,id: u64) -> Result<()> {
        refund_token::send_tokens_back(&context)?;

        Ok(())
    }
}
