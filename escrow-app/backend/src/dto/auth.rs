use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LoginRequest {
    pub wallet_address: String,
    pub signature: String,
    pub nonce: String,
}
