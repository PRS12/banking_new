use uuid::Uuid;

use crate::domain::{
    payment::{PaymentIntent, PaymentRail},
    rail::{RailGateway, RailSubmission},
};

#[derive(Default)]
pub struct InMemoryRailGateway;

#[async_trait::async_trait]
impl RailGateway for InMemoryRailGateway {
    async fn submit(
        &self,
        payment_id: Uuid,
        intent: &PaymentIntent,
    ) -> anyhow::Result<RailSubmission> {
        let prefix = match intent.preferred_rail {
            PaymentRail::Upi => "UPI-NPCI",
            PaymentRail::StablecoinErc20 => "ERC20-TX",
            PaymentRail::StablecoinSolanaSpl => "SOL-SIG",
            PaymentRail::InternalLedger => "INT-BOOK",
        };

        Ok(RailSubmission {
            rail: intent.preferred_rail.clone(),
            payment_id,
            rail_reference: format!("{prefix}-{payment_id}"),
            accepted_by_network: true,
        })
    }
}
