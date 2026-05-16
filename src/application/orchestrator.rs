use std::sync::Arc;

use axum::http::StatusCode;
use chrono::Utc;
use thiserror::Error;
use uuid::Uuid;

use crate::{
    domain::{
        compliance::{ComplianceEngine, Decision, FraudEngine},
        ledger::Ledger,
        payment::{Payment, PaymentIntent, PaymentStatus},
        rail::RailGateway,
    },
    infra::{
        idempotency::IdempotencyStore,
        messaging::{DomainEvent, EventBus},
    },
};

#[derive(Clone)]
pub struct CreatePaymentCommand {
    pub idempotency_key: String,
    pub intent: PaymentIntent,
}

pub struct PaymentOrchestrator {
    idempotency: Arc<dyn IdempotencyStore>,
    fraud: Arc<dyn FraudEngine>,
    compliance: Arc<dyn ComplianceEngine>,
    ledger: Arc<dyn Ledger>,
    rail_gateway: Arc<dyn RailGateway>,
    event_bus: Arc<dyn EventBus>,
}

impl PaymentOrchestrator {
    pub fn new(
        idempotency: Arc<dyn IdempotencyStore>,
        fraud: Arc<dyn FraudEngine>,
        compliance: Arc<dyn ComplianceEngine>,
        ledger: Arc<dyn Ledger>,
        rail_gateway: Arc<dyn RailGateway>,
        event_bus: Arc<dyn EventBus>,
    ) -> Self {
        Self {
            idempotency,
            fraud,
            compliance,
            ledger,
            rail_gateway,
            event_bus,
        }
    }

    pub async fn create_payment(
        &self,
        command: CreatePaymentCommand,
    ) -> Result<Payment, OrchestratorError> {
        if let Some(existing) = self.idempotency.get(&command.idempotency_key).await {
            return Ok(existing);
        }

        validate_intent(&command.intent)?;
        let now = Utc::now();
        let mut payment = Payment {
            payment_id: Uuid::now_v7(),
            status: PaymentStatus::Accepted,
            intent: command.intent,
            rail_reference: None,
            ledger_transaction_id: None,
            failure_code: None,
            created_at: now,
            updated_at: now,
        };

        match self.compliance.screen(&payment.intent).await {
            Decision::Allow => {}
            Decision::Hold { reason } => {
                payment.status = PaymentStatus::ComplianceHold;
                payment.failure_code = Some(reason);
                self.idempotency
                    .put(command.idempotency_key, payment.clone())
                    .await;
                self.event_bus
                    .publish(DomainEvent::PaymentHeld(payment.clone()))
                    .await?;
                return Ok(payment);
            }
            Decision::Deny { reason } => return Err(OrchestratorError::ComplianceDenied(reason)),
        }

        match self.fraud.evaluate(&payment.intent).await {
            Decision::Allow => {}
            Decision::Hold { reason } => {
                payment.status = PaymentStatus::FraudHold;
                payment.failure_code = Some(reason);
                self.idempotency
                    .put(command.idempotency_key, payment.clone())
                    .await;
                self.event_bus
                    .publish(DomainEvent::PaymentHeld(payment.clone()))
                    .await?;
                return Ok(payment);
            }
            Decision::Deny { reason } => return Err(OrchestratorError::FraudDenied(reason)),
        }

        let ledger_tx = self
            .ledger
            .post_authorization(payment.payment_id, &payment.intent)
            .await?;
        payment.status = PaymentStatus::LedgerPosted;
        payment.ledger_transaction_id = Some(ledger_tx.ledger_transaction_id);
        payment.updated_at = Utc::now();
        self.event_bus
            .publish(DomainEvent::LedgerPosted(ledger_tx))
            .await?;

        let submission = self
            .rail_gateway
            .submit(payment.payment_id, &payment.intent)
            .await?;
        payment.status = if submission.accepted_by_network {
            PaymentStatus::RailSubmitted
        } else {
            PaymentStatus::Failed
        };
        payment.rail_reference = Some(submission.rail_reference.clone());
        payment.updated_at = Utc::now();

        self.idempotency
            .put(command.idempotency_key, payment.clone())
            .await;
        self.event_bus
            .publish(DomainEvent::PaymentSubmitted(payment.clone()))
            .await?;
        Ok(payment)
    }

    pub async fn get_payment(&self, payment_id: Uuid) -> Result<Payment, OrchestratorError> {
        self.idempotency
            .find_payment(payment_id)
            .await
            .ok_or(OrchestratorError::PaymentNotFound(payment_id))
    }
}

fn validate_intent(intent: &PaymentIntent) -> Result<(), OrchestratorError> {
    if intent.value.amount <= rust_decimal::Decimal::ZERO {
        return Err(OrchestratorError::Validation(
            "amount must be positive".into(),
        ));
    }
    if intent.debtor.party_id == intent.creditor.party_id {
        return Err(OrchestratorError::Validation(
            "debtor and creditor must differ".into(),
        ));
    }
    Ok(())
}

#[derive(Debug, Error)]
pub enum OrchestratorError {
    #[error("payment not found: {0}")]
    PaymentNotFound(Uuid),
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("compliance denied: {0}")]
    ComplianceDenied(String),
    #[error("fraud denied: {0}")]
    FraudDenied(String),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

impl OrchestratorError {
    pub fn status_tuple(&self) -> (StatusCode, &'static str, String) {
        match self {
            OrchestratorError::PaymentNotFound(_) => {
                (StatusCode::NOT_FOUND, "PAYMENT_NOT_FOUND", self.to_string())
            }
            OrchestratorError::Validation(_) => (
                StatusCode::BAD_REQUEST,
                "VALIDATION_ERROR",
                self.to_string(),
            ),
            OrchestratorError::ComplianceDenied(_) => {
                (StatusCode::FORBIDDEN, "COMPLIANCE_DENIED", self.to_string())
            }
            OrchestratorError::FraudDenied(_) => {
                (StatusCode::FORBIDDEN, "FRAUD_DENIED", self.to_string())
            }
            OrchestratorError::Infrastructure(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INFRASTRUCTURE_ERROR",
                self.to_string(),
            ),
        }
    }
}
