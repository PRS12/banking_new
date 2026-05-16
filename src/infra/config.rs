use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Settings {
    pub http_host: String,
    pub http_port: u16,
    pub region: String,
    pub kafka_brokers: String,
    pub database_url: String,
    pub redis_url: String,
    pub oidc_issuer: String,
}

impl Settings {
    pub fn from_env() -> anyhow::Result<Self> {
        let settings = config::Config::builder()
            .set_default("http_host", "0.0.0.0")?
            .set_default("http_port", 8080)?
            .set_default("region", "ap-south-1")?
            .set_default("kafka_brokers", "localhost:9092")?
            .set_default(
                "database_url",
                "postgres://payment:payment@localhost:5432/payment",
            )?
            .set_default("redis_url", "redis://localhost:6379")?
            .set_default(
                "oidc_issuer",
                "https://idp.bank.example.com/realms/payments",
            )?
            .add_source(config::Environment::with_prefix("PAYMENT").separator("__"))
            .build()?;
        Ok(settings.try_deserialize()?)
    }

    pub fn redacted_summary(&self) -> serde_json::Value {
        serde_json::json!({
            "http_host": self.http_host,
            "http_port": self.http_port,
            "region": self.region,
            "kafka_brokers": self.kafka_brokers,
            "database_url": redact_url(&self.database_url),
            "redis_url": redact_url(&self.redis_url),
            "oidc_issuer": self.oidc_issuer,
        })
    }
}

fn redact_url(value: &str) -> String {
    value
        .split('@')
        .next_back()
        .map(|host| format!("***@{host}"))
        .unwrap_or("***".to_string())
}
