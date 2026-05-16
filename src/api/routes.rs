use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    api::AppState,
    application::orchestrator::{CreatePaymentCommand, OrchestratorError},
    domain::payment::{Payment, PaymentIntent},
};

#[derive(Serialize)]
pub struct Health {
    status: &'static str,
    region: String,
}

pub async fn healthz(State(state): State<AppState>) -> Json<Health> {
    Json(Health {
        status: "ok",
        region: state.settings.region,
    })
}

pub async fn readyz(State(state): State<AppState>) -> Json<Health> {
    Json(Health {
        status: "ready",
        region: state.settings.region,
    })
}

pub async fn create_payment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(intent): Json<PaymentIntent>,
) -> Result<(StatusCode, Json<Payment>), ApiError> {
    let idempotency_key = headers
        .get("Idempotency-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::MissingIdempotencyKey)?
        .to_owned();

    let command = CreatePaymentCommand {
        idempotency_key,
        intent,
    };
    let payment = state.orchestrator.create_payment(command).await?;
    Ok((StatusCode::ACCEPTED, Json(payment)))
}

pub async fn get_payment(
    State(state): State<AppState>,
    Path(payment_id): Path<Uuid>,
) -> Result<Json<Payment>, ApiError> {
    Ok(Json(state.orchestrator.get_payment(payment_id).await?))
}

pub async fn stablecoin_fiat_settlement(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(intent): Json<PaymentIntent>,
) -> Result<(StatusCode, Json<Payment>), ApiError> {
    let idempotency_key = headers
        .get("Idempotency-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::MissingIdempotencyKey)?
        .to_owned();

    let payment = state
        .orchestrator
        .create_payment(CreatePaymentCommand {
            idempotency_key,
            intent,
        })
        .await?;
    Ok((StatusCode::ACCEPTED, Json(payment)))
}

pub enum ApiError {
    MissingIdempotencyKey,
    Orchestrator(OrchestratorError),
}

impl From<OrchestratorError> for ApiError {
    fn from(value: OrchestratorError) -> Self {
        Self::Orchestrator(value)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::MissingIdempotencyKey => (
                StatusCode::BAD_REQUEST,
                "MISSING_IDEMPOTENCY_KEY",
                "Idempotency-Key header is required for all mutating payment APIs".to_string(),
            ),
            ApiError::Orchestrator(err) => err.status_tuple(),
        };

        (
            status,
            Json(serde_json::json!({ "error": code, "message": message })),
        )
            .into_response()
    }
}
