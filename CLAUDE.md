# Vía — CLAUDE.md

Visual Healthcare Integration Platform · Solo Developer Edition · MVP v1.0

Full spec: `Via-SDD-MVP-v1.0.md`

---

## Workspace Structure

```
via/
├── Cargo.toml                 # Workspace root
├── docker-compose.yml
├── frontend/                  # React + Vite
└── crates/
    ├── via-core/              # Connector trait, MessagePayload, ConnectorConfig
    ├── via-api/               # Axum REST + WebSocket
    ├── via-executor/          # Tokio DAG pipeline runner
    ├── via-db/                # SQLx + PostgreSQL migrations
    ├── hl7-mllp/              # TCP-MLLP transport (OSS, futuro crates.io)
    └── connectors/
        ├── via-conn-hl7v2/    # HL7 v2 parser + ACK (consume hl7-mllp)
        ├── via-conn-fhir/     # FHIR R4 source + destination
        ├── via-conn-edi/      # EDI X12 (835, 270/271)
        ├── via-conn-rest/     # HTTP webhook inbound + outbound
        ├── via-conn-csv/      # CSV source + destination
        ├── via-conn-db/       # PostgreSQL + MySQL writer
        ├── via-conn-decidere/ # Decidere AI native (premium)
        └── via-conn-mapper/   # Field Mapper + Filter transforms
```

---

## Tech Stack

### Backend — Rust
| Crate | Version | Uso |
|---|---|---|
| `axum` | 0.7 | REST API + WebSocket |
| `tokio` | 1 (full) | Runtime async |
| `sqlx` | 0.7 (postgres) | Database + migraciones |
| `serde` / `serde_json` | 1 | Serialización |
| `reqwest` | 0.11 | HTTP client (FHIR, REST connectors) |
| `jsonwebtoken` | 9 | JWT auth |
| `aes-gcm` | 0.10 | AES-256-GCM para secrets en DB |
| `tokio-util` | 0.7 | Codec utilities (MLLP framing) |
| `async-trait` | 0.1 | async fn en traits |
| `thiserror` | 1 | Error types por crate |
| `tracing` + `tracing-subscriber` | 0.1 / 0.3 | Structured logging |
| `uuid` | 1 (v4) | IDs de pipelines y mensajes |
| `jsonschema` | 0.17 | Validación de connector config |

### Frontend — TypeScript
| Capa | Tecnología |
|---|---|
| Framework | React 18 + TypeScript |
| Canvas | React Flow (xyflow) v11 |
| Estilos | Tailwind CSS v3 |
| Estado global | Zustand |
| Server state | TanStack Query v5 |
| WebSocket | Native WS API + Zustand |
| Build | Vite 5 |
| Formularios | React Hook Form + Zod |

> **No usar Yew ni ningún framework WASM.** React Flow no tiene equivalente en WASM a calidad de producción.

### Infraestructura
- Docker + Docker Compose (on-premise first)
- PostgreSQL 16
- Nginx (sirve build React)
- Target imagen Docker final: < 50 MB (multi-stage Rust build)

---

## Comandos

### Rust / Workspace
```bash
cargo build                          # Build todo el workspace
cargo build -p <crate>               # Build un crate específico
cargo test                           # Tests de todo el workspace
cargo test -p <crate>                # Tests de un crate específico
cargo test -p <crate> -- --nocapture # Con output de println!
cargo clippy -- -D warnings          # Linter (debe pasar sin warnings)
cargo fmt                            # Formatear código
```

### Base de datos
```bash
sqlx migrate run                     # Aplicar migraciones pendientes
sqlx migrate add <nombre>            # Crear nueva migración
sqlx migrate revert                  # Revertir última migración
```

### Frontend
```bash
cd frontend
npm install                          # Instalar dependencias
npm run dev                          # Dev server (localhost:5173)
npm run build                        # Build de producción
npm run typecheck                    # tsc --noEmit
```

### Docker
```bash
docker compose up -d                 # Levantar API + PostgreSQL
docker compose down                  # Bajar servicios
docker compose logs -f via-api       # Logs del API
docker compose down -v               # Bajar + borrar volúmenes (reset DB)
```

---

## Convenciones

### Arquitectura — Regla fundamental
**Option A positioning, Option B architecture.** Nada hardcodea Decidere como destino especial. El executor llama `process()` en cualquier `Connector` trait object. No existen rutas especiales ni tablas con nombres de producto.

### Crates
- Cada crate tiene una responsabilidad única. No mezclar transporte con parsing (ver `hl7-mllp` vs `via-conn-hl7v2`).
- `hl7-mllp` **no debe importar ningún crate de Vía** — debe poder extraerse a repo independiente sin cambios.
- Todos los connectors implementan el trait `Connector` de `via-core`. El executor no conoce ningún tipo concreto.

### Connector trait — contrato central
```rust
// Toda la lógica de protocolo vive detrás de este contrato.
// El executor solo llama process(). No hay rutas especiales.
async fn process(
    &self,
    config: &ConnectorConfig,
    input: Option<MessagePayload>,
    ctx: &PipelineContext,
) -> Result<Option<MessagePayload>, ConnectorError>;
```

### Errores
- Usar `thiserror` en cada crate para tipos de error propios.
- Nunca usar `unwrap()` en código de producción. Usar `?` y propagar.
- Errores de connector se mapean a `ConnectorError` antes de salir del crate.

### Seguridad y PHI
- Secrets (credenciales, tokens) se almacenan cifrados con AES-256-GCM en `connector_secrets`. Nunca se devuelven en respuestas API tras ser guardados.
- Por defecto, payloads crudos **nunca se persisten**. Solo se guarda el SHA-256 del payload en `message_logs`.
- Debug mode (admin-only, ventana de 30 min) es la única excepción — requiere confirmación explícita.
- Toda query a PostgreSQL usa parámetros de SQLx. Sin interpolación de strings en SQL.

### Logging
- Usar `tracing::info/warn/error` con campos estructurados. Sin `println!` en código de producción.
- Nunca loggear valores de payload que puedan contener PHI. Loggear solo `message_id`, `pipeline_id`, `status`, y `processing_ms`.

### Base de datos
- Sin nombres de producto en tablas o columnas (principio Option B).
- Toda migración en `via-db/migrations/` con nombre `NNN_descripcion.sql`.
- Particionado activo en `message_logs` por mes. Crear partición del mes siguiente antes de necesitarla.

### Frontend
- Formularios de configuración de connectors se auto-generan desde el JSON Schema que expone cada crate (`config_schema()`). No hardcodear campos de config en el frontend.
- JWT almacenado en memoria (no `localStorage`).
- WebSocket en `/ws/pipelines/:id` para logs en tiempo real.

### Tests
- `cargo test` debe estar en verde antes de pasar a la siguiente sesión.
- Tests de integración en `/tests/` en la raíz del workspace.
- Sin tests de UI en fases 1–3. Playwright solo en fase 4.
- Para HL7 v2: usar HAPI Test Panel o sender TCP custom en Rust.
- Para FHIR: usar instancia pública HAPI FHIR como destino de prueba.
- Para EDI: usar archivos CMS 835 de muestra disponibles públicamente.

---

## Orden de Sesiones de Desarrollo

| # | Crate / Target | Fase |
|---|---|---|
| 1 | `via-core`: Connector trait + MessagePayload | 0 |
| 2 | `via-db`: Schema + migraciones SQLx | 0 |
| 3 | `via-api`: Axum skeleton + JWT auth | 0 |
| 4 | `via-api`: Pipelines CRUD | 0 |
| 5 | Frontend: Vite scaffold + login | 0 |
| 6 | Frontend: ReactFlow canvas scaffold | 0 |
| 7 | `via-executor`: Tokio pipeline executor | 1 |
| 8 | `via-conn-rest`: JSON webhook + outbound | 1 |
| 9 | `via-conn-mapper`: Field Mapper | 1 |
| 10 | `via-api`: WebSocket log streaming | 1 |
| 11 | `hl7-mllp`: MLLP Codec + TcpListener | 2 |
| 12 | `via-conn-hl7v2`: HL7 parser + ACK | 2 |
| 13 | `via-conn-fhir`: Source + destination | 2 |
| 14 | `via-conn-edi`: EDI X12 835 | 3 |
| 15 | `via-conn-csv`: Source + destination | 3 |
| 16 | `via-conn-db`: PostgreSQL + MySQL | 3 |
| 17 | Frontend: Properties panel + JSON Schema forms | 3 |
| 18 | Frontend: Error queue UI + retry | 3 |

**Regla:** no comenzar la sesión N+1 hasta que los tests de la sesión N estén en verde.

---

## Variables de Entorno

```bash
DATABASE_URL=postgresql://via:${DB_PASS}@localhost:5432/via
JWT_SECRET=<mínimo 32 bytes aleatorios>
ENCRYPTION_KEY=<AES-256: 32 bytes en base64>
DB_PASS=<password PostgreSQL>
```

Generación segura de claves:
```bash
openssl rand -base64 32   # JWT_SECRET o ENCRYPTION_KEY
```

---

## Roles de Usuario

| Rol | Permisos |
|---|---|
| `admin` | Todo — incluyendo crear usuarios y borrar pipelines |
| `operator` | Crear, configurar, activar y pausar pipelines |
| `viewer` | Solo lectura: logs y estado de pipelines |
