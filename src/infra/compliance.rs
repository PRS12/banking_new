use crate::domain::{
    compliance::{ComplianceEngine, Decision},
    payment::{PaymentIntent, PaymentUseCase},
};

#[derive(Default)]
pub struct StaticComplianceEngine;

#[async_trait::async_trait]
impl ComplianceEngine for StaticComplianceEngine {
    async fn screen(&self, intent: &PaymentIntent) -> Decision {
        if intent.debtor.country == "IR" || intent.creditor.country == "IR" {
            return Decision::Deny {
                reason: "SANCTIONED_JURISDICTION".into(),
            };
        }

        if intent.use_case == PaymentUseCase::CrossBorderSettlement
            && intent.purpose_code.trim().is_empty()
        {
            return Decision::Hold {
                reason: "MISSING_LRS_PURPOSE_CODE".into(),
            };
        }

        Decision::Allow
    }
}
