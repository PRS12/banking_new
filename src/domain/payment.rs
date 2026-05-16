use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentRail {
    Upi,
    StablecoinErc20,
    StablecoinSolanaSpl,
    InternalLedger,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentUseCase {
    P2pTransfer,
    MerchantPayment,
    QrPayment,
    WalletTopUp,
    WalletWithdrawal,
    StablecoinFiatSettlement,
    CrossBorderSettlement,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentStatus {
    Accepted,
    ComplianceHold,
    FraudHold,
    LedgerPosted,
    RailSubmitted,
    Succeeded,
    Failed,
    ReversalPending,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    Inr,
    Usdc,
    Usdt,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Money {
    #[serde(with = "rust_decimal::serde::str")]
    pub amount: Decimal,
    pub currency: Currency,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Party {
    pub party_id: String,
    pub bank_account_ref: Option<String>,
    pub vpa: Option<String>,
    pub wallet_address: Option<String>,
    pub country: String,
    pub kyc_profile_ref: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PaymentIntent {
    pub customer_ref: String,
    pub use_case: PaymentUseCase,
    pub preferred_rail: PaymentRail,
    pub debtor: Party,
    pub creditor: Party,
    pub value: Money,
    pub purpose_code: String,
    pub merchant_ref: Option<String>,
    pub qr_ref: Option<String>,
    pub remittance_info: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Payment {
    pub payment_id: Uuid,
    pub status: PaymentStatus,
    pub intent: PaymentIntent,
    pub rail_reference: Option<String>,
    pub ledger_transaction_id: Option<Uuid>,
    pub failure_code: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
