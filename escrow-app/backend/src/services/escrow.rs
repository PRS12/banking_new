use sqlx::PgPool;
use uuid::Uuid;

use crate::{dto::escrow::CreateEscrowRequest, models::escrow::Escrow};

pub struct EscrowService {
    pool: PgPool,
}

impl EscrowService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, request: CreateEscrowRequest) -> actix_web::Result<Escrow> {
        let escrow = Escrow {
            escrow_id: Uuid::now_v7(),
            offer_pda: format!("offer-{}", Uuid::now_v7()),
            maker_wallet: request.maker_wallet,
            taker_wallet: None,
            mint: request.mint,
            amount: request.amount,
            expiry_ts: request.expiry_ts,
            status: "open".to_string(),
            onchain_signature: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        let _ = &self.pool;
        Ok(escrow)
    }

    pub async fn list_open(&self) -> actix_web::Result<Vec<Escrow>> {
        let _ = &self.pool;
        Ok(Vec::new())
    }
}
