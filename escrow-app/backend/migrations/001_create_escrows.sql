CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE users (
    user_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    wallet_address TEXT NOT NULL UNIQUE,
    email TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE escrows (
    escrow_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    offer_pda TEXT NOT NULL UNIQUE,
    maker_wallet TEXT NOT NULL,
    taker_wallet TEXT,
    mint TEXT NOT NULL,
    amount NUMERIC(38, 0) NOT NULL CHECK (amount > 0),
    expiry_ts BIGINT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open',
    onchain_signature TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
