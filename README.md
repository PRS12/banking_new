# Banking Payment Platform LLD: Stablecoin + UPI

Production-grade backend scaffold for a Tier-1 bank payment platform supporting UPI, stablecoin wallet transfers, stablecoin-to-fiat settlement, merchant payments, QR payments, wallet top-up/withdrawal, P2P transfers, and cross-border stablecoin settlement.

The code is intentionally structured around ports and adapters. Local runs use in-memory adapters; production adapters should bind the same traits to CockroachDB/PostgreSQL, Redis, Redpanda/Kafka, NPCI UPI switch connectivity, bank CBS integrations, HSM/KMS signing, and ERC-20/Solana submitters.

## Repository Map

| Path | Purpose |
|---|---|
| `src/api` | Axum REST surface, health probes, error mapping, idempotency header enforcement |
| `src/application` | Payment orchestration, compliance/fraud checks, ledger posting, rail submission |
| `src/domain` | Banking domain objects, payment rail model, ledger contracts, compliance contracts |
| `src/infra` | Local adapters and production-shaped ports for idempotency, ledger, rails, events |
| `migrations` | PostgreSQL/CockroachDB schema for payment, ledger, outbox, audit, compliance, webhooks |
| `proto` | gRPC contract for internal service-to-service orchestration |
| `deploy/k8s` | Kubernetes deployment with Istio injection, probes, resource policy, secret injection |

## High-Level Architecture

```mermaid
flowchart LR
    C["Mobile / Merchant / Corporate Client"] --> GW["API Gateway + WAF"]
    GW --> AUTH["OIDC / OAuth2 Token Validation"]
    AUTH --> API["Payment API (Axum REST + Tonic gRPC)"]
    API --> IDEMP["Redis Idempotency Store"]
    API --> ORCH["Payment Orchestrator"]
    ORCH --> AML["AML / Sanctions / KYC Screening"]
    ORCH --> FRAUD["Fraud Risk Engine"]
    ORCH --> LEDGER["Ledger Service (CockroachDB)"]
    ORCH --> OUTBOX["Transactional Outbox"]
    OUTBOX --> KAFKA["Kafka / Redpanda"]
    ORCH --> RAIL["Rail Gateway"]
    RAIL --> UPI["NPCI UPI Switch / Sponsor Bank"]
    RAIL --> ERC20["ERC-20 Stablecoin Adapter"]
    RAIL --> SOL["Solana SPL Adapter"]
    KAFKA --> RECON["Retry + Reconciliation Workers"]
    KAFKA --> SETTLE["Settlement Engine"]
    KAFKA --> WEBHOOK["Webhook Dispatcher"]
    KAFKA --> AUDIT["Immutable Audit Sink"]
```

## Payment State Machine

```mermaid
stateDiagram-v2
    [*] --> ACCEPTED
    ACCEPTED --> COMPLIANCE_HOLD: AML/KYC pending
    ACCEPTED --> FRAUD_HOLD: risk review
    ACCEPTED --> LEDGER_POSTED: double-entry authorization
    COMPLIANCE_HOLD --> LEDGER_POSTED: manual approve
    FRAUD_HOLD --> LEDGER_POSTED: manual approve
    COMPLIANCE_HOLD --> FAILED: denied
    FRAUD_HOLD --> FAILED: denied
    LEDGER_POSTED --> RAIL_SUBMITTED: UPI/stablecoin submit accepted
    RAIL_SUBMITTED --> SUCCEEDED: callback/finality confirmed
    RAIL_SUBMITTED --> REVERSAL_PENDING: network reject after posting
    REVERSAL_PENDING --> FAILED: reversal posted
```

## Synchronous API Contract

Every mutating endpoint requires `Idempotency-Key`. In production the key must be scoped by tenant, channel, authenticated subject, request payload hash, and expiry window. A duplicate request returns the original payment response and must not post a second ledger transaction.

```bash
curl -X POST http://localhost:8080/v1/payments \
  -H 'Content-Type: application/json' \
  -H 'Idempotency-Key: merchant-123-order-456' \
  -d '{
    "customer_ref": "cust_001",
    "use_case": "MERCHANT_PAYMENT",
    "preferred_rail": "UPI",
    "debtor": {
      "party_id": "cust_001",
      "bank_account_ref": "acct_tok_001",
      "vpa": "customer@bank",
      "wallet_address": null,
      "country": "IN",
      "kyc_profile_ref": "kyc_001"
    },
    "creditor": {
      "party_id": "merchant_999",
      "bank_account_ref": "nodal_tok_999",
      "vpa": "merchant@bank",
      "wallet_address": null,
      "country": "IN",
      "kyc_profile_ref": "kyc_m_999"
    },
    "value": { "amount": "1250.00", "currency": "INR" },
    "purpose_code": "P2M",
    "merchant_ref": "merchant_999",
    "qr_ref": "upiqr_abc",
    "remittance_info": "invoice inv-456"
  }'
```

## Rail-Specific Design

| Rail | Production adapter responsibilities | Finality model | Reconciliation source |
|---|---|---|---|
| UPI | NPCI request signing, PSP/bank switch integration, VPA validation, UDIR complaint support, timeout handling | Callback plus T+0/T+1 settlement reports | NPCI settlement files, CBS postings, PSP switch logs |
| ERC-20 stablecoin | Chain ID allow-list, gas policy, nonce manager, HSM-backed key signing, token contract allow-list, confirmation depth | Configurable block confirmations | RPC receipt, archive node, custody platform report |
| Solana SPL | Recent blockhash refresh, fee payer policy, token account creation, transaction simulation, HSM/custody signer | Commitment level such as finalized | RPC signature status, custody report |
| Internal ledger | Book transfer between bank-controlled accounts | Strong consistency at ledger commit | CockroachDB ledger and audit tables |

## Ledger Model

The ledger is append-only and double-entry. A payment first posts an authorization movement from customer available balance to a rail clearing account. Settlement workers later move rail clearing to merchant payable, bank nostro/vostro, or stablecoin treasury accounts depending on the use case.

```mermaid
sequenceDiagram
    participant API as Payment API
    participant ORCH as Orchestrator
    participant AML as AML/KYC
    participant FR as Fraud
    participant DB as CockroachDB Ledger
    participant OB as Outbox
    participant RAIL as UPI/Stablecoin Rail
    participant K as Kafka

    API->>ORCH: CreatePayment(idempotency_key, intent)
    ORCH->>AML: screen(intent)
    AML-->>ORCH: allow / hold / deny
    ORCH->>FR: evaluate(intent)
    FR-->>ORCH: allow / hold / deny
    ORCH->>DB: post double-entry authorization
    DB-->>ORCH: ledger_transaction_id
    ORCH->>OB: insert LedgerPosted event in same transaction
    ORCH->>RAIL: submit payment instruction
    RAIL-->>ORCH: rail_reference
    ORCH->>OB: insert PaymentSubmitted event
    OB->>K: publish after commit
```

## RBI, NPCI, AML, and Data Governance Considerations

| Area | Design requirement |
|---|---|
| RBI KYC Master Direction | Store only tokenized KYC references in the payment service. Full KYC evidence remains in the bank KYC platform. |
| AML / PMLA | Screen sender, receiver, wallet address, country, purpose code, sanctions, PEP, adverse media, and velocity patterns before rail submission. |
| UPI / NPCI | Enforce transaction limits, collect purpose and merchant category context, preserve UPI reference IDs, process callbacks idempotently, support dispute and UDIR flows. |
| FEMA / LRS | Cross-border stablecoin settlement requires purpose code, country corridor controls, limits, and reporting hooks. |
| Data localization | Indian customer payment data should remain in approved India regions. Cross-region replication must satisfy bank policy and regulator approvals. |
| PCI-DSS | PAN/card data is out of scope for this service. If card rails are later added, tokenize through a PCI zone and never place PAN in logs, Kafka, or webhooks. |
| Audit | Write immutable audit records for admin actions, manual case decisions, key usage, rail callbacks, webhook delivery changes, and ledger reversals. |

## Distributed Transaction Strategy

The service does not attempt two-phase commit across UPI/blockchain/Kafka. It uses:

1. Local ACID transaction for payment row, ledger rows, and outbox event.
2. Idempotent rail submission using deterministic payment ID and rail-specific idempotency references.
3. Transactional outbox publisher for Kafka.
4. Reconciliation workers for every externally visible state transition.
5. Compensating ledger reversals rather than destructive updates.

## Kafka Topics

| Topic | Key | Producer | Consumers |
|---|---|---|---|
| `payments.payment-submitted.v1` | `payment_id` | Payment API | Webhooks, analytics, reconciliation |
| `payments.ledger-posted.v1` | `payment_id` | Ledger adapter | Settlement engine, audit |
| `payments.rail-callback.v1` | `rail_reference` | Rail gateway | Orchestrator, reconciliation |
| `payments.settlement-batch.v1` | `batch_id` | Settlement engine | Finance ops, reporting |
| `payments.compliance-case.v1` | `case_id` | Compliance engine | Case management, audit |

## Security Model

| Control | Implementation |
|---|---|
| Zero trust | mTLS through Istio/Linkerd, workload identity, no implicit pod-to-pod trust |
| AuthN/AuthZ | OIDC JWT validation at gateway and service, token audience checks, scoped permissions such as `payments:create` |
| Key management | HSM/KMS-backed signing for UPI payloads, webhook signatures, and blockchain transactions |
| Secrets | Vault or cloud secret manager, mounted through CSI, never as plain ConfigMaps |
| Logging | Structured logs with request IDs, no PII, VPA/account/wallet references hashed or tokenized |
| Network | Egress allow-lists for NPCI, bank CBS, custody, RPC providers, AML vendors |
| Supply chain | SLSA provenance, signed containers, SBOM, dependency scanning, image admission policy |

## Availability and DR

| Target | Design |
|---|---|
| Uptime | 99.99% API availability with multi-AZ active-active in primary region |
| RPO | 0 for ledger commits within CockroachDB quorum; Kafka replicated across AZs |
| RTO | Less than 30 minutes for regional failover after compliance approval |
| Back pressure | Kafka lag alarms, queue depth limits, rail circuit breakers |
| Degradation | Allow status queries and webhook retries when rail submission is paused |
| Deployment | Blue-green for API, canary for rail adapters, ArgoCD progressive sync waves |

## Local Run

```bash
cargo run
```

The local service starts on `0.0.0.0:8080` and uses in-memory adapters. Production deployments should replace `src/infra/*` adapters with persistent implementations while keeping domain and application APIs stable.
