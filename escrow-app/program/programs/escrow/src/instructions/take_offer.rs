use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount, Transfer},
};

use crate::{
    errors::EscrowError,
    state::{Offer, OfferStatus, VAULT_SEED},
};

#[derive(Accounts)]
pub struct TakeOffer<'info> {
    #[account(mut)]
    pub taker: Signer<'info>,
    pub mint: Account<'info, Mint>,
    #[account(mut, has_one = mint, has_one = vault)]
    pub offer: Account<'info, Offer>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = taker
    )]
    pub taker_token_account: Account<'info, TokenAccount>,
    #[account(
        mut,
        seeds = [VAULT_SEED, offer.key().as_ref()],
        bump = offer.vault_bump
    )]
    pub vault: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<TakeOffer>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    require!(
        ctx.accounts.offer.status == OfferStatus::Open,
        EscrowError::OfferNotOpen
    );
    require!(
        ctx.accounts.offer.expiry_ts > now,
        EscrowError::OfferExpired
    );

    let offer_key = ctx.accounts.offer.key();
    let signer_seeds: &[&[&[u8]]] = &[&[
        VAULT_SEED,
        offer_key.as_ref(),
        &[ctx.accounts.offer.vault_bump],
    ]];

    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.taker_token_account.to_account_info(),
                authority: ctx.accounts.vault.to_account_info(),
            },
            signer_seeds,
        ),
        ctx.accounts.offer.amount,
    )?;

    ctx.accounts.offer.taker = ctx.accounts.taker.key();
    ctx.accounts.offer.status = OfferStatus::Taken;
    Ok(())
}
