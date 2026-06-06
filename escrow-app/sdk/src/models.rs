use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EscrowOffer {
    pub address: Pubkey,
    pub maker: Pubkey,
    pub taker: Option<Pubkey>,
    pub mint: Pubkey,
    pub vault: Pubkey,
    pub offer_id: u64,
    pub amount: u64,
    pub expiry_ts: i64,
    pub status: OfferStatus,
}

impl EscrowOffer {
    pub fn placeholder(address: Pubkey) -> Self {
        Self {
            address,
            maker: Pubkey::default(),
            taker: None,
            mint: Pubkey::default(),
            vault: Pubkey::default(),
            offer_id: 0,
            amount: 0,
            expiry_ts: 0,
            status: OfferStatus::Open,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferStatus {
    Open,
    Taken,
    Refunded,
}
