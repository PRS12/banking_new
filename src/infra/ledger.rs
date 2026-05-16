use chrono::Utc;
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::domain::{
    ledger::{Ledger, LedgerEntry, LedgerTransaction},
    payment::PaymentIntent,
};

#[derive(Default)]
pub struct InMemoryLedger;

#[async_trait::async_trait]
impl Ledger for InMemoryLedger {
    async fn post_authorization(
        &self,
        payment_id: Uuid,
        intent: &PaymentIntent,
    ) -> anyhow::Result<LedgerTransaction> {
        let amount = intent.value.amount;
        let entries = vec![
            LedgerEntry {
                account_id: format!("customer:{}:available", intent.debtor.party_id),
                currency: intent.value.currency.clone(),
                debit: amount,
                credit: Decimal::ZERO,
            },
            LedgerEntry {
                account_id: format!(
                    "settlement:{}:clearing",
                    rail_account(&intent.preferred_rail)
                ),
                currency: intent.value.currency.clone(),
                debit: Decimal::ZERO,
                credit: amount,
            },
        ];

        Ok(LedgerTransaction {
            ledger_transaction_id: Uuid::now_v7(),
            payment_id,
            entries,
            posted_at: Utc::now(),
        })
    }
}

fn rail_account(rail: &crate::domain::payment::PaymentRail) -> &'static str {
    match rail {
        crate::domain::payment::PaymentRail::Upi => "upi",
        crate::domain::payment::PaymentRail::StablecoinErc20 => "erc20",
        crate::domain::payment::PaymentRail::StablecoinSolanaSpl => "solana",
        crate::domain::payment::PaymentRail::InternalLedger => "internal",
    }
}
