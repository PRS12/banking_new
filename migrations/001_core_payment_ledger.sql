CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TYPE payment_status AS ENUM (
    'ACCEPTED',
    'COMPLIANCE_HOLD',
    'FRAUD_HOLD',
    'LEDGER_POSTED',
    'RAIL_SUBMITTED',
    'SUCCEEDED',
    'FAILED',
    'REVERSAL_PENDING'
);

CREATE TYPE payment_rail AS ENUM (
    'UPI',
    'STABLECOIN_ERC20',
    'STABLECOIN_SOLANA_SPL',
    'INTERNAL_LEDGER'
);

CREATE TABLE payment_intents (
    payment_id UUID PRIMARY KEY,
    idempotency_key TEXT NOT NULL UNIQUE,
    customer_ref TEXT NOT NULL,
    use_case TEXT NOT NULL,
    preferred_rail payment_rail NOT NULL,
    status payment_status NOT NULL,
    amount NUMERIC(38, 18) NOT NULL CHECK (amount > 0),
    currency TEXT NOT NULL,
    debtor JSONB NOT NULL,
    creditor JSONB NOT NULL,
    purpose_code TEXT NOT NULL,
    merchant_ref TEXT,
    qr_ref TEXT,
    remittance_info TEXT,
    rail_reference TEXT,
    ledger_transaction_id UUID,
    failure_code TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE ledger_transactions (
    ledger_transaction_id UUID PRIMARY KEY,
    payment_id UUID NOT NULL REFERENCES payment_intents(payment_id),
    ledger_name TEXT NOT NULL,
    posted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    reversal_of UUID REFERENCES ledger_transactions(ledger_transaction_id),
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb
);

CREATE TABLE ledger_entries (
    ledger_entry_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ledger_transaction_id UUID NOT NULL REFERENCES ledger_transactions(ledger_transaction_id),
    account_id TEXT NOT NULL,
    currency TEXT NOT NULL,
    debit NUMERIC(38, 18) NOT NULL DEFAULT 0 CHECK (debit >= 0),
    credit NUMERIC(38, 18) NOT NULL DEFAULT 0 CHECK (credit >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK ((debit > 0 AND credit = 0) OR (credit > 0 AND debit = 0))
);

CREATE TABLE outbox_events (
    event_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    aggregate_type TEXT NOT NULL,
    aggregate_id UUID NOT NULL,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    headers JSONB NOT NULL DEFAULT '{}'::jsonb,
    published_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_payment_intents_customer_created ON payment_intents(customer_ref, created_at DESC);
CREATE INDEX idx_payment_intents_status ON payment_intents(status);
CREATE INDEX idx_ledger_entries_account_currency ON ledger_entries(account_id, currency);
CREATE INDEX idx_outbox_unpublished ON outbox_events(created_at) WHERE published_at IS NULL;
