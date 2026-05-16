use serde::{Deserialize, Serialize};

use super::payment::PaymentIntent;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Hold { reason: String },
    Deny { reason: String },
}

#[async_trait::async_trait]
pub trait FraudEngine: Send + Sync {
    async fn evaluate(&self, intent: &PaymentIntent) -> Decision;
}

#[async_trait::async_trait]
pub trait ComplianceEngine: Send + Sync {
    async fn screen(&self, intent: &PaymentIntent) -> Decision;
}
