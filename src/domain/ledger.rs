use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::payment::{Currency, PaymentIntent};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LedgerEntry {
    pub account_id: String,
    pub currency: Currency,
    #[serde(with = "rust_decimal::serde::str")]
    pub debit: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub credit: Decimal,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LedgerTransaction {
    pub ledger_transaction_id: Uuid,
    pub payment_id: Uuid,
    pub entries: Vec<LedgerEntry>,
    pub posted_at: DateTime<Utc>,
}

#[async_trait]
pub trait Ledger: Send + Sync {
    async fn post_authorization(
        &self,
        payment_id: Uuid,
        intent: &PaymentIntent,
    ) -> anyhow::Result<LedgerTransaction>;
}
