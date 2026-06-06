use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount, Transfer},
};

use crate::{
    errors::EscrowError,
    state::{Offer, OfferStatus, OFFER_SEED, VAULT_SEED},
};

#[derive(Accounts)]
#[instruction(offer_id: u64)]
pub struct MakeOffer<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,
    pub mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = maker
    )]
    pub maker_token_account: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = maker,
        space = 8 + Offer::INIT_SPACE,
        seeds = [OFFER_SEED, maker.key().as_ref(), offer_id.to_le_bytes().as_ref()],
        bump
    )]
    pub offer: Account<'info, Offer>,
    #[account(
        init,
        payer = maker,
        token::mint = mint,
        token::authority = vault,
        seeds = [VAULT_SEED, offer.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<MakeOffer>, offer_id: u64, amount: u64, expiry_ts: i64) -> Result<()> {
    require!(amount > 0, EscrowError::InvalidAmount);

    let transfer_accounts = Transfer {
        from: ctx.accounts.maker_token_account.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
        authority: ctx.accounts.maker.to_account_info(),
    };

    token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            transfer_accounts,
        ),
        amount,
    )?;

    let offer = &mut ctx.accounts.offer;
    offer.maker = ctx.accounts.maker.key();
    offer.taker = Pubkey::default();
    offer.mint = ctx.accounts.mint.key();
    offer.vault = ctx.accounts.vault.key();
    offer.offer_id = offer_id;
    offer.amount = amount;
    offer.expiry_ts = expiry_ts;
    offer.status = OfferStatus::Open;
    offer.bump = ctx.bumps.offer;
    offer.vault_bump = ctx.bumps.vault;

    Ok(())
}
