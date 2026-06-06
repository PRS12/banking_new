use thiserror::Error;

pub type Result<T> = std::result::Result<T, EscrowSdkError>;

#[derive(Debug, Error)]
pub enum EscrowSdkError {
    #[error(transparent)]
    Rpc(#[from] solana_client::client_error::ClientError),
    #[error(transparent)]
    Anyhow(#[from] anyhow::Error),
}
