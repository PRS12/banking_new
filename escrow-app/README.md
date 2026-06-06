# Escrow App

Full-stack Solana escrow application scaffold.

## Structure

| Path | Purpose |
|---|---|
| `.github/workflows` | CI and deployment workflows |
| `program` | Anchor smart contract workspace |
| `sdk` | Rust SDK client for PDA derivation and RPC helpers |
| `backend` | Actix Web API server with SQLx migrations |
| `frontend` | React + TypeScript + Next.js UI |
| `docker-compose.yml` | Local Postgres, backend, and frontend runtime |

## Local Development

```bash
cd escrow-app
docker compose up
```

Run pieces individually:

```bash
cd program
anchor test

cd ../sdk
cargo test

cd ../backend
cargo run

cd ../frontend
npm install
npm run dev
```

## Smart Contract Flow

```mermaid
sequenceDiagram
    participant Maker
    participant Program as Anchor Escrow Program
    participant Vault as Token Vault PDA
    participant Taker

    Maker->>Program: make_offer(offer_id, amount, expiry_ts)
    Program->>Vault: transfer maker tokens into vault
    Taker->>Program: take_offer()
    Program->>Taker: release vault tokens
    Maker->>Program: refund_offer() after expiry
    Program->>Maker: return vault tokens
```
