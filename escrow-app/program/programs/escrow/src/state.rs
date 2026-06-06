use anchor_lang::prelude::*;

pub const OFFER_SEED: &[u8] = b"offer";
pub const VAULT_SEED: &[u8] = b"vault";

#[account]
#[derive(InitSpace)]
pub struct Offer {
    pub maker: Pubkey,
    pub taker: Pubkey,
    pub mint: Pubkey,
    pub vault: Pubkey,
    pub offer_id: u64,
    pub amount: u64,
    pub expiry_ts: i64,
    pub status: OfferStatus,
    pub bump: u8,
    pub vault_bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum OfferStatus {
    Open,
    Taken,
    Refunded,
}
