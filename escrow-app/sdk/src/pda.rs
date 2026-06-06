use solana_sdk::pubkey::Pubkey;

pub const OFFER_SEED: &[u8] = b"offer";
pub const VAULT_SEED: &[u8] = b"vault";

pub fn offer_pda(program_id: &Pubkey, maker: &Pubkey, offer_id: u64) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[OFFER_SEED, maker.as_ref(), offer_id.to_le_bytes().as_ref()],
        program_id,
    )
}

pub fn vault_pda(program_id: &Pubkey, offer: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[VAULT_SEED, offer.as_ref()], program_id)
}
