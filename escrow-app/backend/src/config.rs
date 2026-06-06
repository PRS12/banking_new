use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub jwt_issuer: String,
    pub solana_rpc_url: String,
    pub escrow_program_id: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            app_host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            app_port: env::var("APP_PORT")
                .unwrap_or_else(|_| "8081".to_string())
                .parse()?,
            database_url: env::var("DATABASE_URL")?,
            jwt_issuer: env::var("JWT_ISSUER").unwrap_or_else(|_| "escrow-app".to_string()),
            solana_rpc_url: env::var("SOLANA_RPC_URL")?,
            escrow_program_id: env::var("ESCROW_PROGRAM_ID")?,
        })
    }
}
