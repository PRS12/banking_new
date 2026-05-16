use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::payment::{PaymentIntent, PaymentRail};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RailSubmission {
    pub rail: PaymentRail,
    pub payment_id: Uuid,
    pub rail_reference: String,
    pub accepted_by_network: bool,
}

#[async_trait]
pub trait RailGateway: Send + Sync {
    async fn submit(
        &self,
        payment_id: Uuid,
        intent: &PaymentIntent,
    ) -> anyhow::Result<RailSubmission>;
}
