pub mod routes;

use std::sync::Arc;

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};

use crate::{application::orchestrator::PaymentOrchestrator, infra::config::Settings};

#[derive(Clone)]
pub struct AppState {
    pub orchestrator: Arc<PaymentOrchestrator>,
    pub settings: Settings,
}

pub fn router(orchestrator: Arc<PaymentOrchestrator>, settings: Settings) -> Router {
    let state = AppState {
        orchestrator,
        settings,
    };

    Router::new()
        .route("/healthz", get(routes::healthz))
        .route("/readyz", get(routes::readyz))
        .route("/v1/payments", post(routes::create_payment))
        .route("/v1/payments/:payment_id", get(routes::get_payment))
        .route(
            "/v1/settlements/stablecoin-fiat",
            post(routes::stablecoin_fiat_settlement),
        )
        .with_state(state)
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
}
