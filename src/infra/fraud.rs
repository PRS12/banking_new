use rust_decimal::Decimal;

use crate::domain::{
    compliance::{Decision, FraudEngine},
    payment::PaymentIntent,
};

#[derive(Default)]
pub struct StaticFraudEngine;

#[async_trait::async_trait]
impl FraudEngine for StaticFraudEngine {
    async fn evaluate(&self, intent: &PaymentIntent) -> Decision {
        if intent.value.amount > Decimal::new(100_000_000, 2) {
            Decision::Hold {
                reason: "HIGH_VALUE_PAYMENT_REVIEW".into(),
            }
        } else {
            Decision::Allow
        }
    }
}
