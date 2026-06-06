use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Offer amount must be greater than zero")]
    InvalidAmount,
    #[msg("Offer is not open")]
    OfferNotOpen,
    #[msg("Offer has expired")]
    OfferExpired,
    #[msg("Offer has not expired yet")]
    OfferNotExpired,
    #[msg("Unauthorized signer for this escrow operation")]
    Unauthorized,
}
