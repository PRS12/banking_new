use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::domain::{ledger::LedgerTransaction, payment::Payment};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", content = "payload")]
pub enum DomainEvent {
    PaymentHeld(Payment),
    LedgerPosted(LedgerTransaction),
    PaymentSubmitted(Payment),
}

#[async_trait]
pub trait EventBus: Send + Sync {
    async fn publish(&self, event: DomainEvent) -> anyhow::Result<()>;
}

pub struct TracingEventBus;

#[async_trait]
impl EventBus for TracingEventBus {
    async fn publish(&self, event: DomainEvent) -> anyhow::Result<()> {
        tracing::info!(event = %serde_json::to_string(&event)?, "domain event published");
        Ok(())
    }
}
