use solana_sdk::pubkey::Pubkey;

use crate::Result;

pub fn parse_pubkey(value: &str) -> Result<Pubkey> {
    Ok(value.parse()?)
}
