use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Serialize, sqlx::FromRow)]
pub struct Escrow {
    pub escrow_id: Uuid,
    pub offer_pda: String,
    pub maker_wallet: String,
    pub taker_wallet: Option<String>,
    pub mint: String,
    pub amount: String,
    pub expiry_ts: i64,
    pub status: String,
    pub onchain_signature: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
