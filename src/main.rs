mod api;
mod application;
mod domain;
mod infra;

use std::{net::SocketAddr, sync::Arc};

use api::router;
use application::orchestrator::PaymentOrchestrator;
use infra::{
    compliance::StaticComplianceEngine, config::Settings, fraud::StaticFraudEngine,
    idempotency::InMemoryIdempotencyStore, ledger::InMemoryLedger, messaging::TracingEventBus,
    rail::InMemoryRailGateway,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                "banking_payment_platform=info,tower_http=info,axum=info".into()
            }),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let settings = Settings::from_env()?;
    tracing::info!(settings = %settings.redacted_summary(), "loaded payment platform settings");
    let orchestrator = Arc::new(PaymentOrchestrator::new(
        Arc::new(InMemoryIdempotencyStore::default()),
        Arc::new(StaticFraudEngine),
        Arc::new(StaticComplianceEngine),
        Arc::new(InMemoryLedger),
        Arc::new(InMemoryRailGateway),
        Arc::new(TracingEventBus),
    ));

    let app = router(orchestrator, settings.clone());
    let addr: SocketAddr = format!("{}:{}", settings.http_host, settings.http_port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "payment platform api listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown requested");
}
