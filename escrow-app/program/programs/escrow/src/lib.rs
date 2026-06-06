use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use instructions::*;

declare_id!("Escrow1111111111111111111111111111111111111");

#[program]
pub mod escrow {
    use super::*;

    pub fn make_offer(
        ctx: Context<MakeOffer>,
        offer_id: u64,
        amount: u64,
        expiry_ts: i64,
    ) -> Result<()> {
        instructions::make_offer::handler(ctx, offer_id, amount, expiry_ts)
    }

    pub fn take_offer(ctx: Context<TakeOffer>) -> Result<()> {
        instructions::take_offer::handler(ctx)
    }

    pub fn refund_offer(ctx: Context<RefundOffer>) -> Result<()> {
        instructions::refund_offer::handler(ctx)
    }
}
