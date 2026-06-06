use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::escrow::Escrow;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CreateEscrowRequest {
    pub maker_wallet: String,
    pub mint: String,
    pub amount: String,
    pub expiry_ts: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EscrowResponse {
    pub escrow_id: Uuid,
    pub offer_pda: String,
    pub maker_wallet: String,
    pub taker_wallet: Option<String>,
    pub mint: String,
    pub amount: String,
    pub expiry_ts: i64,
    pub status: String,
    pub onchain_signature: Option<String>,
}

impl From<Escrow> for EscrowResponse {
    fn from(value: Escrow) -> Self {
        Self {
            escrow_id: value.escrow_id,
            offer_pda: value.offer_pda,
            maker_wallet: value.maker_wallet,
            taker_wallet: value.taker_wallet,
            mint: value.mint,
            amount: value.amount,
            expiry_ts: value.expiry_ts,
            status: value.status,
            onchain_signature: value.onchain_signature,
        }
    }
}
