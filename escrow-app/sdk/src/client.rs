use solana_client::rpc_client::RpcClient;
use solana_sdk::{pubkey::Pubkey, signature::Signer, transaction::Transaction};

use crate::{models::EscrowOffer, pda, Result};

pub struct EscrowClient {
    rpc: RpcClient,
    program_id: Pubkey,
}

impl EscrowClient {
    pub fn new(rpc_url: impl Into<String>, program_id: Pubkey) -> Self {
        Self {
            rpc: RpcClient::new(rpc_url.into()),
            program_id,
        }
    }

    pub fn offer_pda(&self, maker: &Pubkey, offer_id: u64) -> (Pubkey, u8) {
        pda::offer_pda(&self.program_id, maker, offer_id)
    }

    pub fn vault_pda(&self, offer: &Pubkey) -> (Pubkey, u8) {
        pda::vault_pda(&self.program_id, offer)
    }

    pub fn fetch_offer(&self, offer: &Pubkey) -> Result<EscrowOffer> {
        let _account = self.rpc.get_account(offer)?;
        Ok(EscrowOffer::placeholder(*offer))
    }

    pub fn send_transaction<S: Signer>(&self, tx: &mut Transaction, signer: &S) -> Result<String> {
        let blockhash = self.rpc.get_latest_blockhash()?;
        tx.sign(&[signer], blockhash);
        Ok(self.rpc.send_and_confirm_transaction(tx)?.to_string())
    }
}
