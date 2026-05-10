# VÍA
## Visual Healthcare Integration Platform
### Spec Driven Design — MVP v1.0
**Solo Developer Edition · May 2026**

---

## Table of Contents

1. [Product Identity & Vision](#1-product-identity--vision)
2. [Viability Assessment](#2-viability-assessment)
3. [The Option A / Option B Architectural Principle](#3-the-option-a--option-b-architectural-principle)
4. [Target Personas](#4-target-personas)
5. [MVP Scope](#5-mvp-scope)
6. [Technical Architecture](#6-technical-architecture)
7. [Core Connector Trait (via-core)](#7-core-connector-trait-via-core)
8. [Database Schema](#8-database-schema)
9. [API Contract (Axum — via-api)](#9-api-contract-axum--via-api)
10. [Connector Specifications](#10-connector-specifications)
11. [Visual Canvas — UX Specification](#11-visual-canvas--ux-specification)
12. [Deployment Strategy](#12-deployment-strategy)
13. [Security & HIPAA Compliance](#13-security--hipaa-compliance)
14. [Monetization Model](#14-monetization-model)
15. [Solo Developer Roadmap](#15-solo-developer-roadmap)
16. [Claude Code Session Guide](#16-claude-code-session-guide)
17. [Risk Matrix](#17-risk-matrix)
18. [Open Questions — Owner Decisions Required](#18-open-questions--owner-decisions-required)

---

## 1. Product Identity & Vision

### 1.1 Product Name & Brand

**Vía** *(from Spanish/Latin "vía" — path, channel, way through)*

Vía is a standalone, visual no-code healthcare integration platform. It enables hospital IT staff, clinical informaticists, and health tech developers to connect any clinical system to any other — EHR to LIS, LIS to FHIR server, EDI clearinghouse to database — by dragging and dropping protocol connectors on a canvas. No HL7 engineering certification required.

> **Founding Principle:** *"Build Option A architecture, but design every layer for Option B from day 1."*
> Every connector is an equal citizen. No system is hardcoded as the center. Decidere AI is one connector among many — a premium native one, but architecturally identical to any other destination.

### 1.2 Elevator Pitch

Vía is to Mirth Connect what Figma was to Illustrator for web designers: it takes a capability that required specialist certification and makes it accessible to the intelligent professional who understands the problem but not the protocol internals.

### 1.3 The Problem Statement

When a hospital wants two of its systems to exchange data — say, getting HL7 v2 lab results from a LIS into a FHIR-compliant analytics platform — the integration pipeline requires:

- An MLLP/TCP server listening for HL7 v2 ORU messages
- A parser for MSH, PID, OBR, OBX segments
- ACK message generation (AA/AE/AR) — if missing, the LIS will block and retry
- Data normalization into the target format (FHIR Observation resource)
- Error handling, retry logic, and audit logging

Today that task costs $25,000–$150,000 per integration project (external consultant) or requires a $3,000–$8,000 Mirth Connect certification. Vía encodes all of that protocol complexity into a pre-built, tested, configurable connector node. The hospital IT admin just configures the port number and maps three fields.

### 1.4 The Real-World Flow Vía Unlocks

Customer-validated example already being requested:

```
[EDI X12 835 Listener]  ──▶  [EDI Parser]  ──▶  [Field Mapper]  ──▶  [FHIR R4 ExplanationOfBenefit Writer]

Previously: 3–4 weeks with a certified Mirth Connect engineer
With Vía:   30-minute canvas configuration, zero code
```

---

## 2. Viability Assessment

### 2.1 Market Pain — Concrete Numbers

| Pain Point | Market Cost |
|---|---|
| Mirth Connect certification course | $3,000 – $8,000 + 3–5 weeks |
| Rhapsody (Orion Health) annual license | $50,000 – $200,000+ / year |
| MuleSoft Health Cloud annual license | $80,000 – $250,000+ / year |
| HL7 integration consultant (hourly) | $150 – $350 USD / hr |
| Typical HL7 point-to-point project | $25,000 – $150,000 total |
| Average calendar time for HL7 project | 4 – 12 weeks |

### 2.2 Competitive Positioning

| Product | Visual Canvas | Healthcare-Native | No-Code | Price |
|---|---|---|---|---|
| Mirth Connect (NextGen) | No (XML config) | Yes | No | Free OSS / $$ support |
| Rhapsody | Partial | Yes | No | $$$$ |
| Azure Health Data Services | No | Partial (FHIR) | No | $$$ |
| n8n | Yes | No | Yes | $ OSS |
| Stack AI | Yes | No | Yes | $$ |
| **VÍA** | **Yes** | **Yes** | **Yes** | **$** |

> ✅ **Verdict: Viable. High confidence.** The visual + healthcare-native + low-cost position is genuinely unoccupied. n8n proved the no-code integration market works at scale. Nobody has applied that UX paradigm to healthcare protocols with production-grade HL7/FHIR support. LATAM is especially underserved — Mirth Connect expertise is scarce and Rhapsody is unaffordable for most regional hospitals.

### 2.3 Regulatory Tailwinds

- **21st Century Cures Act (USA):** Mandates FHIR R4 interoperability — creates immediate demand for FHIR connectors
- **ONC Final Rule:** Prohibits information blocking — hospitals must share data, need tools to do so
- **Colombia Res. 866 / NOM-024 (Mexico) / LGPD (Brazil):** Structured EHR data exchange increasingly required in LATAM — same integration problem, far less tooling available

---

## 3. The Option A / Option B Architectural Principle

This principle is the single most important architectural decision in Vía. It must be understood before writing the first line of code.

### 3.1 Definitions

**Option A:** Vía ships as the integration layer for Decidere AI. Every pipeline ends at Decidere. Simple positioning, fast to market, defensible with existing Decidere customers.

**Option B:** Vía connects any system to any system. Decidere AI is one connector among many. Triples the addressable market.

### 3.2 The Resolution

Ship with **Option A positioning**. Build with **Option B architecture**. When the market is ready — or when customers ask (they already are) — you flip a positioning switch, not an engineering one.

### 3.3 Concrete Architectural Implications

Every layer of the system must reflect this principle:

| Layer | Option A Temptation — Avoid | Option B Design — Build This |
|---|---|---|
| Connector Registry | Hardcode Decidere as the destination | All connectors registered identically; Decidere is one entry |
| Pipeline Executor | Special-case Decidere output handling | Executor calls `process()` on any connector trait; no special paths |
| Internal Message Format | Use Decidere's payload schema as canonical | Universal `MessagePayload` struct; Decidere connector maps internally |
| Config API | Endpoints structured around `/decidere/` routes | Fully generic `/connectors/`, `/pipelines/` — no product name in routes |
| Web Canvas | Pre-select Decidere as the destination | All nodes are equal; Decidere shown as "Featured" but not default |
| Database | `pipeline_decidere_config` table | `connector_config JSONB`; `type` field distinguishes connectors |

---

## 4. Target Personas

### Persona 1 — Marco · Hospital IT Administrator

| Attribute | Detail |
|---|---|
| Role | IT infrastructure manager, 120-bed regional hospital |
| Technical level | Intermediate (networking, Windows Server, basic SQL) |
| Pain | Quoted $35,000 by a consultant for a Mirth Connect implementation |
| Goal | Get the integration done in-house, in days, without a 3-month learning curve |
| Key need | Visual feedback, pre-built templates, zero command-line |

### Persona 2 — Dra. Patricia · Clinical Informatics Lead

| Attribute | Detail |
|---|---|
| Role | Physician turned clinical informatics lead, 300-bed hospital |
| Technical level | Low-intermediate (understands workflows, basic data concepts) |
| Pain | Knows what data analytics needs from the LIS but cannot communicate it to IT in protocol terms |
| Goal | Validate and approve data flow configurations herself without depending on IT |
| Key need | Human-readable pipeline descriptions, clinical terminology in UI |

### Persona 3 — Ing. Sofía · Health Tech Startup Developer

| Attribute | Detail |
|---|---|
| Role | Backend developer at a 10-person digital health startup |
| Technical level | High (REST APIs, Docker, databases) |
| Pain | Integrating with 6 different hospital systems; custom parsers eating 40% of sprint capacity |
| Goal | Ship integrations faster with reliable, tested, reusable connectors |
| Key need | Code-level access when needed, REST API for programmatic triggers, detailed logs |

---

## 5. MVP Scope

### 5.1 In Scope — MVP v1.0

| # | Feature | Priority |
|---|---|---|
| 1 | Visual canvas — drag-and-drop node editor | P0 Must Have |
| 2 | HL7 v2 Listener (MLLP · ADT, ORU, ORM) | P0 Must Have |
| 3 | FHIR R4 Source connector (read Patient, Observation, DiagnosticReport) | P0 Must Have |
| 4 | FHIR R4 Destination connector (write resources) | P0 Must Have |
| 5 | Custom REST/JSON (inbound + outbound) | P0 Must Have |
| 6 | CSV / Flat File (source + destination) | P0 Must Have |
| 7 | EDI X12 Listener (835, 270/271) | P0 Must Have |
| 8 | Database Writer (PostgreSQL, MySQL) | P0 Must Have |
| 9 | Field Mapper transform node | P0 Must Have |
| 10 | Decidere AI destination connector (native, premium) | P0 Must Have |
| 11 | Pipeline execution logs — per-message audit trail | P0 Must Have |
| 12 | Pipeline save / activate / deactivate | P0 Must Have |
| 13 | JWT authentication (Admin, Operator, Viewer roles) | P0 Must Have |
| 14 | Error queue + manual retry | P1 Should Have |
| 15 | Pre-built pipeline templates (5 at launch) | P1 Should Have |
| 16 | Filter / Conditional transform node | P1 Should Have |
| 17 | DICOM connector | P2 Future |
| 18 | ML-based field auto-mapping | P2 Future |
| 19 | Multi-tenant cloud management plane | P2 Future |
| 20 | Connector SDK for third-party developers | P2 Future |

### 5.2 Out of Scope — MVP v1.0

- DICOM / medical imaging pipeline
- NLP transformation nodes
- Mobile application
- SSO / SAML enterprise authentication
- Multi-tenant SaaS management plane
- Connector marketplace
- Direct EHR write-back via HL7 v2 (read-only HL7 in MVP; FHIR write-back included)

---

## 6. Technical Architecture

### 6.1 High-Level System Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                           VÍA PLATFORM                             │
│                                                                     │
│  ┌──────────────┐    ┌───────────────────────────────────────────┐  │
│  │   WEB UI     │    │           RUST CORE ENGINE                │  │
│  │  React +     │◄──►│                                           │  │
│  │  ReactFlow   │    │  ┌────────────┐   ┌───────────────────┐  │  │
│  └──────────────┘    │  │  Pipeline  │   │  Connector        │  │  │
│         │            │  │  Executor  │   │  Registry         │  │  │
│  ┌──────────────┐    │  │  (Tokio)   │   │  (Trait Objects)  │  │  │
│  │  CONFIG API  │    │  └─────┬──────┘   └───────────────────┘  │  │
│  │  (Axum REST) │    │        │                                  │  │
│  │  WebSocket   │    │  ┌─────▼──────────────────────────────┐  │  │
│  └──────────────┘    │  │       Protocol Adapters             │  │  │
│                      │  │  HL7v2 │ FHIR │ EDI │ REST │ CSV   │  │  │
│                      │  │  DB Writer │ Decidere Native       │  │  │
│                      │  └────────────────────────────────────┘  │  │
│                      └───────────────────────────────────────────┘  │
│                                     │                               │
│  ┌──────────────────────────────────▼──────────────────────────┐   │
│  │                      PostgreSQL 16                           │   │
│  │   pipelines │ connectors │ users │ audit_logs │ error_queue  │   │
│  └─────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────┘
         │                                           │
         ▼                                           ▼
  [External Systems]                         [Any Destination]
  LIS, EHR, Clearinghouse,                   FHIR Server, Database,
  PM, Telemedicine...                         REST API, CSV, Decidere AI...
```

### 6.2 Rust Workspace Structure

The backend is organized as a Cargo workspace. Each connector is a separate crate — this maps directly to individual Claude Code sessions. **One crate = one focused implementation session.**

```
via/
├── Cargo.toml                    # Workspace root
├── docker-compose.yml
├── frontend/                     # React + Vite app
│
├── crates/
│   ├── via-core/                 # Connector trait, MessagePayload, PipelineContext
│   ├── via-api/                  # Axum REST API + WebSocket server
│   ├── via-executor/             # Tokio pipeline executor, DAG runner
│   ├── via-db/                   # SQLx database layer, migrations
│   │
│   ├── hl7-mllp/                 # MLLP transport (tokio-util Codec) — OSS, futuro crates.io
│   │                             # via-conn-hl7v2 depende de este crate vía path dep
│   │
│   └── connectors/
│       ├── via-conn-hl7v2/       # HL7 v2 parser + ACK (consume hl7-mllp para el transporte)
│       ├── via-conn-fhir/        # FHIR R4 source + destination
│       ├── via-conn-edi/         # EDI X12 parser (835, 270/271)
│       ├── via-conn-rest/        # Generic HTTP inbound + outbound
│       ├── via-conn-csv/         # CSV/flat file source + destination
│       ├── via-conn-db/          # PostgreSQL + MySQL writer
│       ├── via-conn-decidere/    # Decidere AI native (premium)
│       └── via-conn-mapper/      # Field Mapper + Filter transforms
```

### 6.3 Key Rust Crates

| Crate | Version | Purpose |
|---|---|---|
| `axum` | 0.7 | Web framework for Config API |
| `tokio` | 1 (full) | Async runtime — pipeline executor |
| `sqlx` | 0.8 (postgres, runtime-tokio, tls-rustls) | Database access, migrations |
| `serde` / `serde_json` | 1 | Serialization — all message formats |
| `uuid` | 1 (v4) | Pipeline and message IDs |
| `tracing` / `tracing-subscriber` | 0.1 / 0.3 | Structured logging |
| `jsonschema` | 0.17 | Connector config validation |
| `reqwest` | 0.11 | HTTP client — FHIR, REST connectors |
| `tokio-util` | 0.7 | Codec utilities — MLLP frame parsing |
| `aes-gcm` | 0.10 | AES-256-GCM encryption for stored secrets |
| `jsonwebtoken` | 9 | JWT auth |
| `async-trait` | 0.1 | async fn in trait definitions |
| `thiserror` | 1 | Ergonomic error types per crate |
| `config` | 0.13 | Configuration loading (env + file) |

---

## 7. Core Connector Trait (via-core)

This is the heart of the entire system. Every connector — source, transform, or destination — implements this single Rust trait. The executor calls only this interface; it has no knowledge of protocols.

```rust
// crates/via-core/src/lib.rs

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[async_trait]
pub trait Connector: Send + Sync {
    /// Unique type identifier (e.g. "hl7v2_listener", "fhir_r4_destination")
    fn connector_type(&self) -> &'static str;

    /// JSON Schema defining all user-configurable fields
    fn config_schema(&self) -> Value;

    /// Schema of data this connector produces (None for destinations)
    fn output_schema(&self) -> Option<Value>;

    /// Pre-deployment validation — check connectivity, credentials
    async fn validate(&self, config: &ConnectorConfig) -> Result<(), ConnectorError>;

    /// Core processing — called by executor for every message
    async fn process(
        &self,
        config: &ConnectorConfig,
        input: Option<MessagePayload>,  // None for source connectors
        ctx: &PipelineContext,
    ) -> Result<Option<MessagePayload>, ConnectorError>;
    //         ^^^^ None for terminal destinations
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessagePayload {
    pub message_id: uuid::Uuid,
    pub pipeline_id: uuid::Uuid,
    pub source_connector: String,
    pub ingested_at: chrono::DateTime<chrono::Utc>,
    pub payload: Value,              // The actual data (normalized to JSON)
    pub metadata: MessageMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    pub source_protocol: String,     // "HL7v2", "FHIR_R4", "EDI_X12", etc.
    pub original_message_type: Option<String>, // "ORU^R01", "835", etc.
    pub processing_steps: Vec<String>,
    pub tags: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorConfig {
    pub connector_id: uuid::Uuid,
    pub connector_type: String,
    pub config: Value,               // Validated against config_schema
}
```

> **The analogy:** This trait is a USB port. Every protocol is a device that fits it. The executor only knows about the port — it does not care what device is plugged in. Decidere AI is just another device.

---

## 8. Database Schema

PostgreSQL 16. All migrations managed by SQLx. The schema reflects the Option B principle: no product names in table or column names.

```sql
-- migrations/001_initial.sql

CREATE TABLE users (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email         TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('admin','operator','viewer')),
    created_at    TIMESTAMPTZ DEFAULT now()
);

CREATE TABLE pipelines (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name         TEXT NOT NULL,
    description  TEXT,
    status       TEXT NOT NULL DEFAULT 'draft'
                   CHECK (status IN ('draft','active','paused','error')),
    canvas_state JSONB NOT NULL DEFAULT '{}'::jsonb, -- ReactFlow graph state
    created_by   UUID REFERENCES users(id),
    created_at   TIMESTAMPTZ DEFAULT now(),
    updated_at   TIMESTAMPTZ DEFAULT now()
);

CREATE TABLE connector_configs (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pipeline_id    UUID REFERENCES pipelines(id) ON DELETE CASCADE,
    node_id        TEXT NOT NULL,  -- ReactFlow node ID
    connector_type TEXT NOT NULL,  -- e.g. "hl7v2_listener", "fhir_r4_destination"
    config         JSONB NOT NULL, -- Encrypted secrets stored separately
    position_x     FLOAT,
    position_y     FLOAT,
    created_at     TIMESTAMPTZ DEFAULT now()
);

CREATE TABLE connector_secrets (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    connector_id    UUID REFERENCES connector_configs(id) ON DELETE CASCADE,
    key_name        TEXT NOT NULL,
    encrypted_value TEXT NOT NULL,  -- AES-256-GCM encrypted
    created_at      TIMESTAMPTZ DEFAULT now()
);

CREATE TABLE pipeline_edges (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pipeline_id UUID REFERENCES pipelines(id) ON DELETE CASCADE,
    source_node TEXT NOT NULL,
    target_node TEXT NOT NULL,
    edge_id     TEXT NOT NULL  -- ReactFlow edge ID
);

-- Partitioned by day for performance at scale
CREATE TABLE message_logs (
    id               UUID DEFAULT gen_random_uuid(),
    pipeline_id      UUID NOT NULL,
    message_id       UUID NOT NULL,
    source_connector TEXT,
    dest_connector   TEXT,
    status           TEXT NOT NULL CHECK (status IN ('processing','success','failed','retrying')),
    error_details    TEXT,
    processing_ms    INTEGER,
    payload_hash     TEXT,  -- SHA-256 of payload; raw PHI never stored by default
    logged_at        TIMESTAMPTZ DEFAULT now()
) PARTITION BY RANGE (logged_at);

CREATE TABLE message_logs_2026_05 PARTITION OF message_logs
    FOR VALUES FROM ('2026-05-01') TO ('2026-06-01');

CREATE TABLE error_queue (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pipeline_id UUID REFERENCES pipelines(id),
    message_id  UUID NOT NULL,
    error_type  TEXT NOT NULL,
    error_msg   TEXT,
    payload     JSONB, -- Stored only when debug mode enabled
    retry_count INTEGER DEFAULT 0,
    max_retries INTEGER DEFAULT 3,
    next_retry  TIMESTAMPTZ,
    created_at  TIMESTAMPTZ DEFAULT now()
);
```

---

## 9. API Contract (Axum — via-api)

RESTful API consumed by the React frontend. WebSocket endpoint for real-time pipeline status. All routes prefixed with `/api/v1`.

| Method | Endpoint | Auth | Description |
|---|---|---|---|
| POST | `/auth/login` | None | Issue JWT + refresh token |
| POST | `/auth/refresh` | None | Rotate refresh token |
| GET | `/pipelines` | Any role | List all pipelines with status |
| POST | `/pipelines` | Admin/Operator | Create pipeline |
| GET | `/pipelines/:id` | Any role | Get pipeline with canvas state |
| PUT | `/pipelines/:id` | Admin/Operator | Update pipeline canvas + config |
| DELETE | `/pipelines/:id` | Admin | Delete pipeline (must be paused) |
| POST | `/pipelines/:id/activate` | Admin/Operator | Deploy pipeline |
| POST | `/pipelines/:id/pause` | Admin/Operator | Pause pipeline |
| POST | `/pipelines/:id/validate` | Admin/Operator | Pre-flight validation |
| GET | `/connectors` | Any role | List all connector types + schemas |
| POST | `/connectors/test` | Admin/Operator | Test a connector config |
| GET | `/logs/:pipeline_id` | Any role | Query message logs (paginated) |
| GET | `/errors/:pipeline_id` | Any role | List error queue entries |
| POST | `/errors/:id/retry` | Admin/Operator | Manual retry of a failed message |
| GET | `/templates` | Any role | List pre-built pipeline templates |
| POST | `/templates/:id/instantiate` | Admin/Operator | Create pipeline from template |
| GET | `/users` | Admin | List users |
| POST | `/users` | Admin | Create user |
| WS | `/ws/pipelines/:id` | Any role | Real-time log stream + status updates |

---

## 10. Connector Specifications

### 10.1 HL7 v2 Listener (Source) — `via-conn-hl7v2`

| Property | Detail |
|---|---|
| Protocol | MLLP (Minimum Lower Layer Protocol) over TCP |
| Supported messages | ADT^A01, ADT^A08, ADT^A28, ORU^R01, ORM^O01, MDM^T02 |
| Config fields | Port (default 2575), encoding (UTF-8/Latin-1), ACK mode (Auto/Manual) |
| Output | Normalized JSON with parsed HL7 segments as nested keys |
| Special | Auto-sends ACK (AA/AE/AR) — critical for HL7 compliance; senders will queue/retry without it |
| Claude Code note | El transporte MLLP vive en el crate `hl7-mllp` (separado). Build order: 1) `hl7-mllp` codec, 2) HL7 segment parser en `via-conn-hl7v2`, 3) ACK builder. |

### 10.2 FHIR R4 Source + Destination — `via-conn-fhir`

| Property | Detail |
|---|---|
| Protocol | HTTPS REST |
| Supported resources | Patient, Observation, DiagnosticReport, Encounter, Condition, ExplanationOfBenefit |
| Auth | Bearer Token, Basic Auth, SMART on FHIR (OAuth2 — P1) |
| Source config | Base URL, resource type, search parameters, polling interval |
| Destination config | Base URL, resource type, operation (create/update), auth |
| Output (source) | FHIR JSON resource verbatim, or mapped via Field Mapper node |

### 10.3 EDI X12 Listener — `via-conn-edi`

| Property | Detail |
|---|---|
| Supported transactions | 835 (Remittance), 270/271 (Eligibility), 837P/837I (Claims) |
| Delivery | SFTP polling or HTTP file upload via UI |
| Config fields | SFTP host/user/key, polling interval, transaction set filter |
| Output | Normalized JSON: ISA envelope + GS group + ST transaction as nested objects |
| Customer use case | EDI 835 → Field Mapper → FHIR ExplanationOfBenefit destination |

### 10.4 Custom REST / JSON — `via-conn-rest`

| Property | Detail |
|---|---|
| Direction | Source (webhook listener) + Destination (outbound HTTP) |
| Auth (inbound) | API key validation in header or query param |
| Auth (outbound) | None, Basic, Bearer, API Key |
| Config fields | URL, method (GET/POST/PUT), headers (key-value pairs), body template |
| Output | Raw JSON response; fields extractable via JSONPath in Mapper node |

### 10.5 CSV / Flat File — `via-conn-csv`

| Property | Detail |
|---|---|
| Direction | Source (upload or directory poll) + Destination (file write) |
| Config fields | Delimiter, has header row, date format, encoding, output path (destination) |
| Schema inference | Auto-detects column names and data types on first upload |
| Output (source) | Array of row objects as JSON |
| Destination behavior | Writes `MessagePayload` fields as CSV rows to configured path |

### 10.6 Database Writer — `via-conn-db`

| Property | Detail |
|---|---|
| Direction | Destination only (MVP) |
| Supported DBs | PostgreSQL, MySQL |
| Config fields | Connection string (encrypted), target table, field-to-column mapping |
| Operation | INSERT or UPSERT (configurable conflict key) |
| Safety | Connection string stored encrypted in `connector_secrets`; never returned in API |

### 10.7 Field Mapper (Transform) — `via-conn-mapper`

| Property | Detail |
|---|---|
| Type | Transform node (reads + writes `MessagePayload.payload`) |
| UI | Visual source field → destination field mapping table; drag-to-connect |
| Operations | Rename, type cast, static value injection, CONCAT, DATE_FORMAT expressions |
| HL7 helper | Shows HL7 segment/field reference (e.g. `PID.5.1` = patient last name) when upstream is HL7 v2 |
| FHIR helper | Shows FHIR resource paths when upstream is FHIR connector |

### 10.8 Decidere AI Destination — `via-conn-decidere`

| Property | Detail |
|---|---|
| Type | Destination connector (premium native) |
| Protocol | Internal HTTP to Decidere FastAPI backend |
| Config fields | Decidere base URL, API key, patient ID field mapping, target condition |
| Differentiator | Schema-aware: knows Decidere payload structure; auto-maps common HL7/FHIR patient fields |
| Architecture note | Implements the same `Connector` trait as every other connector — no special executor path |

---

## 11. Visual Canvas — UX Specification

### 11.1 Frontend Stack

| Layer | Technology | Rationale |
|---|---|---|
| Framework | React 18 + TypeScript | Mature ecosystem, type safety, Claude Code excels with it |
| Canvas | React Flow (xyflow) v11 | Industry standard for node editors; used by n8n and Retool in production |
| Styling | Tailwind CSS v3 | Rapid development, consistent design tokens |
| State | Zustand | Lightweight; perfect for shared canvas + sidebar state |
| Server state | TanStack Query v5 | Pipeline data fetching, cache invalidation |
| WebSocket | Native WS API + Zustand | Real-time pipeline execution status |
| Build | Vite 5 | Fast dev server, optimal production build |
| Forms | React Hook Form + Zod | Config panels auto-generated from connector JSON Schema |

> ⚠️ **Do NOT use Yew or any Rust WASM frontend framework.** Yew is years behind React in ecosystem maturity. The canvas requires React Flow — there is no WASM alternative at production quality. The Rust backend communicates with the React frontend via REST + WebSocket. This is the correct architecture.

### 11.2 Screen Layout

```
┌──────────────────────────────────────────────────────────────────────┐
│ TOP BAR: [Vía logo] [Pipeline Name ✏] [● Active]  [Save]  [Deploy]  │
├──────────┬───────────────────────────────────────┬───────────────────┤
│          │                                       │                   │
│ SIDEBAR  │          CANVAS                       │  PROPERTIES       │
│ (left)   │                                       │  PANEL (right)    │
│          │  ┌──────────┐   ┌──────────┐         │                   │
│ SOURCES  │  │HL7 v2    ├──►│  Field   ├──►...   │  [Node Selected]  │
│ ──────── │  │ Listener │   │  Mapper  │         │                   │
│ HL7 v2   │  └──────────┘   └──────────┘         │  Config fields    │
│ FHIR R4  │                                       │  auto-generated   │
│ REST     │  ┌──────────┐   ┌──────────┐         │  from JSON Schema │
│ CSV      │  │ EDI 835  ├──►│  FHIR R4 │         │                   │
│ EDI X12  │  │ Listener │   │  Dest.   │         │  [Test Connection]│
│          │  └──────────┘   └──────────┘         │                   │
│ TRANSFORMS│                                      │                   │
│ ──────── │                                       │                   │
│ Mapper   │                                       │                   │
│ Filter   │                                       │                   │
│          │                                       │                   │
│ DEST.    │                                       │                   │
│ ──────── │                                       │                   │
│ FHIR R4  │                                       │                   │
│ REST     │                                       │                   │
│ CSV      │                                       │                   │
│ Database │                                       │                   │
│ Decidere │                                       │                   │
├──────────┴───────────────────────────────────────┴───────────────────┤
│ LOG PANEL: [● 142 msg/hr] [3 errors ⚠] [Last: ORU^R01 · 12ms · ✓]  │
└──────────────────────────────────────────────────────────────────────┘
```

### 11.3 Key User Flows

#### Flow A — New Pipeline from Template *(Primary Flow)*

1. Click "+ New Pipeline" → choose "From Template"
2. Select "LIS → FHIR Server (Lab Results)"
3. Template loads with HL7 v2 Listener → Field Mapper → FHIR R4 Destination
4. Properties panel opens on HL7 node: set port (2575) and message type (ORU^R01)
5. Click "Test Connection" → system confirms port is listenable
6. Click FHIR Destination node → set base URL + Bearer token
7. Click "Validate Pipeline" → pre-flight check on all nodes
8. Click "Deploy" → pipeline goes live, nodes turn green

**Target: under 10 minutes from template to live pipeline.**

#### Flow B — Custom Pipeline from Scratch

1. Drag HL7 v2 Listener from sidebar onto canvas
2. Configure in Properties panel; click Test Connection
3. Drag Field Mapper; connect edge HL7 → Mapper
4. Mapper shows HL7 field reference on left, destination fields on right; drag to map
5. Drag FHIR R4 Destination; connect Mapper → FHIR
6. Validate and Deploy

#### Flow C — Monitoring & Error Recovery

1. Dashboard shows all pipelines with live status badges
2. Click pipeline → bottom log panel shows live message feed via WebSocket
3. Filter by status (SUCCESS / FAILED / RETRYING)
4. Click a FAILED message → error details + "Retry" button
5. Admin can pause pipeline, fix config, and re-deploy

---

## 12. Deployment Strategy

### 12.1 Recommendation: On-Premise First

> **Decision: Ship Vía v1.0 as an on-premise Docker deployment. Add SaaS in v2 (12+ months post-MVP).**
>
> Healthcare IT buyers will not send clinical message traffic to a cloud they do not control until you have brand trust, signed BAAs, and ideally SOC2. *"Your data never leaves your server"* eliminates the #1 procurement objection in healthcare IT.

### 12.2 Docker Compose Deployment

```yaml
# docker-compose.yml
version: "3.9"
services:
  via-api:
    image: via-platform/api:latest
    build: ./crates/via-api
    ports:
      - "8080:8080"      # REST API + WebSocket
    environment:
      - DATABASE_URL=postgresql://via:${DB_PASS}@db:5432/via
      - JWT_SECRET=${JWT_SECRET}
      - ENCRYPTION_KEY=${ENCRYPTION_KEY}  # AES-256 key for secrets
    depends_on: [db]

  via-ui:
    image: via-platform/ui:latest
    build: ./frontend
    ports:
      - "80:80"          # Nginx serving React build
      - "443:443"

  db:
    image: postgres:16
    volumes:
      - via-data:/var/lib/postgresql/data
    environment:
      - POSTGRES_DB=via
      - POSTGRES_USER=via
      - POSTGRES_PASSWORD=${DB_PASS}

volumes:
  via-data:
```

### 12.3 System Requirements

| Requirement | Minimum | Recommended |
|---|---|---|
| CPU | 4 vCPU | 8 vCPU |
| RAM | 8 GB | 16 GB |
| Disk | 50 GB SSD | 200 GB SSD |
| OS | Ubuntu 22.04 LTS | Ubuntu 22.04 LTS / RHEL 8+ |
| Windows | Windows Server 2019 + Docker Desktop | Windows Server 2022 |

### 12.4 First-Run Setup Wizard

On first launch, a web-based setup wizard (`/setup` route) handles:

- Admin account creation (username + password)
- License key entry and validation
- Database connection test
- Auto-generation of JWT secret and encryption key (stored in `.env`)
- Optional TLS certificate upload (or proceed with self-signed)
- Redirect to main canvas on completion

---

## 13. Security & HIPAA Compliance

### 13.1 Technical Safeguards

| Safeguard | Implementation |
|---|---|
| Encryption in transit | TLS 1.2+ on all connections; MLLP-S support for HL7 over TLS |
| Encryption at rest | PostgreSQL volume encrypted at OS level; connector secrets AES-256-GCM before storage |
| Access control | RBAC: Admin (full), Operator (configure + deploy), Viewer (logs only) |
| Audit trail | Every pipeline action logged with user ID, timestamp, and action type |
| PHI handling | Default: raw message payloads never persisted — only payload hash (SHA-256) |
| Session management | JWT (8h expiry) + refresh token rotation; tokens invalidated on logout |
| Secret storage | Credentials stored encrypted; never returned in API responses after save |

### 13.2 Critical PHI Design Decision

> 🔴 **By default, Vía does NOT store raw message payloads.**
>
> Only metadata and SHA-256 hashes are persisted. Raw PHI flows through memory only and is never written to disk. This dramatically simplifies HIPAA BAA scope and is a key sales argument.
>
> A **Debug Mode** (admin-only, 30-minute rolling window) can temporarily enable payload storage for troubleshooting, with explicit acknowledgment that PHI will be stored.

### 13.3 Pre-Compliance Checklist for First Pilot

- [ ] Signed BAA template (healthcare attorney — ~$500–2,000 one-time)
- [ ] Security policy document (data handling, retention, incident response)
- [ ] Vulnerability disclosure process
- [ ] SOC 2 Type 1 audit — target Month 8–10 post-MVP (~$15,000–30,000)

---

## 14. Monetization Model

### 14.1 Pricing Tiers — On-Premise Annual License

| Tier | Price | Limits | Target |
|---|---|---|---|
| **Starter** | $2,400 / year (~$200/mo) | 3 active pipelines · 2 users · 10k msg/day | Clinics, small health tech startups |
| **Professional** | $7,200 / year (~$600/mo) | 15 active pipelines · 10 users · 100k msg/day | Regional hospitals, mid-size health systems |
| **Enterprise** | $18,000+ / year (custom) | Unlimited · priority support · custom connectors | Large hospital networks, EHR vendors |

**Why this pricing works:**
- Starter undercuts a single hour of HL7 consultant time ($200 vs $150–350/hr)
- Professional costs less than one day of a certified Mirth Connect consultant
- Enterprise is 10x cheaper than a Rhapsody annual license

### 14.2 Decidere AI Bundle

For customers using both products: Vía + Decidere AI bundle at 20% combined discount. The Decidere native connector makes Decidere AI integration frictionless — this creates a defensible moat. Once a hospital has configured their pipelines in Vía, switching the downstream AI system becomes extremely costly.

### 14.3 Revenue Evolution

- **Year 1:** On-premise annual licenses — low overhead, validate demand
- **Year 2:** SaaS tier for smaller customers — higher margin, recurring
- **Year 3:** Connector marketplace with revenue share for third-party developers

---

## 15. Solo Developer Roadmap

> **Build Context:** Designed for a single developer using Claude Code for agentic programming. Timelines are realistic for this setup. Each phase ends with a testable, demonstrable milestone. The architecture is modular so each Claude Code session can focus on one crate or component without requiring full system context.

### Phase 0 — Foundation (Weeks 1–5)

**Goal:** The skeleton runs. A developer can authenticate, create a blank pipeline, and save it to the database.

| Task | Crate / Component | Notes |
|---|---|---|
| Cargo workspace setup with all crates as stubs | Workspace root | Define all Cargo.toml files upfront even if crates are empty |
| `via-core`: Connector trait + MessagePayload + ConnectorConfig | via-core | **The most important file in the project — do this first** |
| `via-db`: PostgreSQL schema + SQLx migrations | via-db | Run `migrations/001_initial.sql` |
| `via-api`: Axum skeleton with `/health` endpoint | via-api | Verify server starts and responds |
| `via-api`: JWT auth (login, refresh, middleware) | via-api | Use `jsonwebtoken` crate |
| `via-api`: Pipelines CRUD (no executor yet) | via-api | Save/load `canvas_state` as JSONB |
| Docker Compose local dev environment | Infrastructure | API + PostgreSQL. UI comes later. |
| Frontend: Vite + React + TypeScript scaffold | frontend/ | `npm create vite@latest` |
| Frontend: Login screen + auth flow | frontend/ | JWT stored in memory (not localStorage) |
| Frontend: Empty canvas with ReactFlow + sidebar scaffold | frontend/ | Dummy nodes only — no real connectors yet |

**✅ Milestone:** Admin logs in, creates a pipeline named "Test", places two dummy nodes, saves, and reloads — nodes are still there.

---

### Phase 1 — First Real Pipeline (Weeks 6–10)

**Goal:** A real JSON message flows through the system end-to-end. The executor is alive.

| Task | Crate / Component | Notes |
|---|---|---|
| `via-executor`: Tokio pipeline executor (DAG runner) | via-executor | Start simple: linear chain. Add branching in Phase 2. |
| `via-conn-rest`: Inbound JSON webhook listener | via-conn-rest | First real connector — POST endpoint, produces MessagePayload |
| `via-conn-rest`: Outbound HTTP destination | via-conn-rest | Sends `MessagePayload.payload` as JSON POST |
| `via-conn-mapper`: Field Mapper transform node | via-conn-mapper | Key-to-key renaming first; expressions later |
| `via-api`: WebSocket endpoint for live logs | via-api | Pipeline executor broadcasts to WS subscribers |
| `via-db`: `message_logs` insert on every processed message | via-db | Store hash + status + timing |
| Frontend: Properties panel — auto-generated from JSON Schema | frontend/ | Use `react-jsonschema-form` or build custom |
| Frontend: Real-time log panel (WebSocket consumer) | frontend/ | Show last 50 messages with status badges |
| Frontend: Activate / Pause pipeline toggle | frontend/ | Calls `POST /pipelines/:id/activate` |

**✅ Milestone:** A REST webhook sends a JSON payload → Field Mapper renames two fields → Outbound REST posts to a test endpoint. Full log visible in the canvas UI.

---

### Phase 2 — HL7 v2 + FHIR (Weeks 11–18)

**Goal:** Healthcare protocols working. This is the hardest phase — budget the most time here.

| Task | Crate / Component | Notes |
|---|---|---|
| `hl7-mllp`: MLLP Codec (tokio-util) — frame reader/writer | hl7-mllp | **Start here — test con bytes TCP crudos antes de tocar HL7. Crate OSS independiente, path dep en workspace.** |
| `hl7-mllp`: Tokio TcpListener server (one task per connection) | hl7-mllp | `tokio::net::TcpListener`; expone stream de frames a `via-conn-hl7v2` |
| `via-conn-hl7v2`: HL7 v2 segment parser (MSH, PID, OBR, OBX) | via-conn-hl7v2 | Consume `hl7-mllp`; parsea a `serde_json::Value` con segment paths como claves |
| `via-conn-hl7v2`: ACK generation (AA/AE/AR) | via-conn-hl7v2 | **Crítico — senders bloquean sin ACK** |
| `via-conn-fhir`: FHIR R4 source (GET + search) | via-conn-fhir | Use `reqwest`; target Patient + Observation first |
| `via-conn-fhir`: FHIR R4 destination (POST/PUT resource) | via-conn-fhir | Validate resource type before sending |
| Field Mapper: HL7 segment reference helper in UI | frontend/ | Show PID.3, PID.5.1 etc. with human descriptions |
| Frontend: "Test Connection" for HL7 + FHIR nodes | frontend/ | Calls `POST /connectors/test` |
| Integration test: LIS → ORU^R01 → FHIR Observation | Tests | Use HAPI Test Panel or custom Rust TCP sender |

**✅ Milestone:** A real LIS (or test sender) sends ORU^R01, Vía parses it, maps PID and OBX fields, and writes a FHIR Observation resource to a test FHIR server (HAPI FHIR public instance).

---

### Phase 3 — Full Connector Set (Weeks 19–24)

**Goal:** All MVP connectors functional. First pipeline template deployable in under 10 minutes.

| Task | Crate / Component | Notes |
|---|---|---|
| `via-conn-csv`: CSV source (upload + directory poll) | via-conn-csv | Use `csv` Rust crate |
| `via-conn-csv`: CSV destination (file write) | via-conn-csv | Write to configured output path |
| `via-conn-edi`: EDI X12 parser (835 remittance first) | via-conn-edi | Parse ISA/GS/ST loops; most complex connector after HL7 |
| `via-conn-edi`: 270/271 eligibility | via-conn-edi | Add after 835 is working |
| `via-conn-db`: PostgreSQL writer | via-conn-db | Use `sqlx`; map `MessagePayload` fields to columns |
| `via-conn-db`: MySQL writer | via-conn-db | Add `mysql` feature flag to `sqlx` |
| Error queue + manual retry UI | via-api + frontend | `error_queue` table + retry endpoint + UI panel |
| 5 pre-built pipeline templates | via-api | Store as JSON seeds; load via `/templates` endpoint |
| Filter / Conditional transform node | via-conn-mapper | Pass/drop message based on field value condition |

**✅ Milestone:** All connector types functional. EDI 835 → Field Mapper → FHIR ExplanationOfBenefit works end-to-end. Template pipeline deployable in under 10 minutes.

---

### Phase 4 — Hardening & Pilot Ready (Weeks 25–30)

**Goal:** Production-ready for first paying customer on their own server.

| Task | Component | Notes |
|---|---|---|
| First-run setup wizard (web-based) | frontend/ | Admin creation, license key, TLS config |
| License key enforcement | via-api | HMAC-signed key; validate pipeline count + users against tier |
| OWASP Top 10 review | via-api | SQLx parameterized queries already prevent injection |
| Load test: 1,000 HL7 messages/min sustained | via-executor | Use `wrk` or custom Rust load generator |
| Quickstart documentation | Docs | Installation guide + first pipeline walkthrough |
| Connector reference documentation | Docs | One page per connector with all config fields and examples |
| Docker image optimization | Infrastructure | Multi-stage Rust build — target <50MB final image |
| Automated PostgreSQL backup script | Infrastructure | `pg_dump` on cron; restore instructions in docs |

**✅ Milestone:** First pilot customer installs Vía on their server using only the quickstart guide, with no assistance from you.

---

## 16. Claude Code Session Guide

This section is your operational guide for using Claude Code to build Vía. Each session should be scoped to **one crate or component**. Claude Code performs best with focused, bounded context.

### 16.1 Session Structure

- Start each session by providing this SDD as context, plus the specific crate's `Cargo.toml`
- State the crate name and the exact function or module you are building
- Always provide the `via-core` trait definitions — every connector crate depends on them
- End each session with a working test (unit or integration) that validates the feature
- **Commit to Git after each working session — Claude Code sessions have no memory between runs**

### 16.2 Recommended Session Order

| Session # | Crate / Target | Context to Provide |
|---|---|---|
| 1 | `via-core`: Connector trait + MessagePayload | This SDD Section 7 |
| 2 | `via-db`: Schema + SQLx migrations | This SDD Section 8 + via-core types |
| 3 | `via-api`: Axum skeleton + JWT auth | This SDD Section 9 + via-db models |
| 4 | `via-api`: Pipelines CRUD | Section 9 + existing API code |
| 5 | Frontend: Vite scaffold + login | Section 11 + API auth endpoints |
| 6 | Frontend: ReactFlow canvas scaffold | Section 11.2 layout spec |
| 7 | `via-executor`: Tokio pipeline executor | Section 6.1 + via-core trait |
| 8 | `via-conn-rest`: JSON webhook + outbound | Section 10.4 + via-core trait |
| 9 | `via-conn-mapper`: Field Mapper | Section 10.7 + via-core trait |
| 10 | `via-api`: WebSocket log streaming | Section 9 WS endpoint + executor events |
| 11 | `hl7-mllp`: MLLP Codec + TcpListener server | Section 10.1 + RFC 2575 MLLP spec. Crate OSS — diseñar la interfaz del crate (tipos públicos, Codec trait) como si fuera independiente desde el día 1 |
| 12 | `via-conn-hl7v2`: HL7 segment parser + ACK | Session 11 code + HL7 v2.5 spec excerpts. Depende de `hl7-mllp` vía path dep |
| 13 | `via-conn-fhir`: Source + destination | Section 10.2 + FHIR R4 Patient/Observation spec |
| 14 | `via-conn-edi`: EDI X12 835 parser | Section 10.3 + X12 835 loop structure reference |
| 15 | `via-conn-csv`: Source + destination | Section 10.5 + csv crate docs |
| 16 | `via-conn-db`: PostgreSQL + MySQL writer | Section 10.6 + sqlx docs |
| 17 | Frontend: Properties panel + JSON Schema forms | Section 11 + connector config schemas |
| 18 | Frontend: Error queue UI + retry | Section 11.3 Flow C + error_queue schema |

### 16.3 Example Session Prompt Template

```
Context: I am building Vía, a visual healthcare integration platform.
The full SDD is attached.

Current task: Implement the hl7-mllp crate (Session 11).
This is a standalone OSS crate — it lives in the Vía workspace for now
(path dependency) but will eventually be published to crates.io independently.

hl7-mllp is a pure TCP-MLLP transport layer. It has no knowledge of HL7
message content. Its responsibilities are:

  1. Implement tokio_util::codec::Codec for MLLP framing:
     - Decode: read VT (0x0B) + payload bytes + FS (0x1C) + CR (0x0D)
     - Encode: wrap a raw byte payload in MLLP framing for sending
  2. Provide a TcpListener wrapper (using tokio::net::TcpListener) that
     accepts connections and yields decoded frames as a stream
  3. Send a raw ACK frame back to the sender (byte-level only —
     ACK content is AA/AE/AR, built by via-conn-hl7v2, not this crate)

Do NOT implement any HL7 segment parsing — that belongs in via-conn-hl7v2.
Do NOT depend on via-core or any other Vía crate — hl7-mllp must remain
self-contained so it can be extracted to its own repo cleanly.

Include unit tests for:
  - Frame decoding with valid MLLP byte sequences
  - Frame decoding with incomplete/partial frames (stream buffering)
  - Frame encoding (wrapping payload in VT + FS + CR)
```

### 16.4 Testing Strategy for Solo Dev

- **Unit tests in each crate:** `cargo test` — always green before moving to next session
- **Integration tests** in a `/tests/` directory at workspace root — test full pipeline flows
- Use **HAPI FHIR public test server** as FHIR destination for Phase 2 testing
- Use **HAPI Test Panel** (Java app) or custom Rust TCP sender to test HL7 v2 listener
- Use freely available **CMS sample 835 files** to test EDI parser
- **Do not write UI tests in Phase 1–3;** add Playwright tests in Phase 4 only

---

## 17. Risk Matrix

| Risk | Probability | Impact | Mitigation |
|---|---|---|---|
| HL7 v2 MLLP implementation more complex than estimated | High | High | `hl7-mllp` tiene su propia sesión (11) antes de tocar el parser. Al estar aislado, errores de framing no bloquean el desarrollo del parser HL7. Test con tráfico LIS real en sesión 12. |
| Rust borrow checker complexity slows development | Medium | Medium | Claude Code handles most borrow checker issues well. Use `Arc<T>` + `Mutex<T>` for shared state. |
| EDI X12 835 loop structure is complex | High | Medium | Budget a dedicated full session (14). Use freely available CMS sample 835 files as test data from day 1. |
| React Flow performance at 50+ nodes | Low | Medium | Limit canvas to 50 nodes in MVP. React Flow handles this easily. Add virtualization later if needed. |
| First customer needs a connector not in MVP | Medium | Low | The Connector trait makes adding new connectors fast. Use custom REST/JSON as a bridge for any gap. |
| PHI accidentally logged in plaintext | Low | Critical | Code review every log statement before Phase 4. Automated test that sends known PHI string and confirms it does not appear in `message_logs`. |
| Solo developer burnout / scope creep | Medium | High | Strict phase discipline. Do not start Phase N+1 until Phase N milestone passes. |
| Hospital IT requires vendor certification before purchase | Medium | High | Prepare SOC2 Type 1 roadmap for Month 8–10. Offer signed BAA from first pilot. On-premise deployment reduces this barrier significantly. |

---

## 18. Open Questions — Owner Decisions Required

### Must Decide Before Phase 0

- [ ] **Domain acquisition** — confirm brand and acquire domain (e.g., `via.health`, `viaplatform.io`, `viahealth.io`)
- [ ] **Decidere connector tier** — included in all tiers, or Enterprise-only as a premium upsell?
- [ ] **Primary launch market** — LATAM vs. USA? Affects documentation language and compliance requirements.

### Should Decide Before Phase 2

- [ ] **First pilot partner** — which hospital or clinic? A design partner from day 1 dramatically reduces product risk. Ideal: a partner with a real LIS you can test HL7 v2 messages against.
- [ ] **Legal** — engage a healthcare attorney for BAA template before Phase 4 (~$500–2,000 one-time).

### Can Defer Until Post-MVP

- [ ] Connector SDK for third-party developers
- [ ] SaaS cloud offering and multi-tenant architecture
- [ ] Connector marketplace and revenue share model

---

*Vía · Spec Driven Design v1.0 · May 2026*
*Next review: After Phase 1 milestone completion*
