# Tasks: via-db

**Spec:** `Via-SDD-MVP-v1.0.md` §8 (Database Schema)
**Crate path:** `crates/via-db/`
**Sesión de desarrollo:** Sesión 2 (SDD §16.2)
**Depende de:** `via-core` (para tipos `Uuid`, no importa directamente — modelos propios)
**Consumen este crate:** `via-api`, `via-executor`

### Decisiones de diseño — tipos no especificados en el SDD

**Fix de esquema en `message_logs`:** El SDD declara `id UUID PRIMARY KEY` sobre una tabla
particionada por `RANGE (logged_at)`. PostgreSQL exige que la clave de partición forme parte
de la PRIMARY KEY en tablas particionadas. Se cambia a `PRIMARY KEY (id, logged_at)`.

**`connector_secrets` — unicidad:** Se agrega `UNIQUE (connector_id, key_name)` para evitar
claves de secret duplicadas por conector.

**Queries — estilo runtime (no macros):** Se usa `sqlx::query_as::<_, T>()` (runtime) en vez
de `sqlx::query_as!` (macro con verificación en compilación). Esto permite `cargo build` sin
`DATABASE_URL` ni modo offline. Las queries siguen siendo fuertemente tipadas en Rust.

**DbPool:** Se re-exporta `sqlx::PgPool` como `DbPool` para que `via-api` no importe sqlx
directamente en su interfaz pública.

**Tests de integración:** Requieren PostgreSQL. Ejecutar con:
```bash
docker compose up -d db
export DATABASE_URL=postgresql://via:dev@localhost:5432/via
cargo test -p via-db
```

---

## Relevant Files

### New Files
- `crates/via-db/Cargo.toml`
- `crates/via-db/src/lib.rs`
- `crates/via-db/src/error.rs` — `DbError`
- `crates/via-db/src/pool.rs` — `connect()`, re-export `DbPool`
- `crates/via-db/src/models/mod.rs` — re-exports
- `crates/via-db/src/models/user.rs`
- `crates/via-db/src/models/pipeline.rs`
- `crates/via-db/src/models/connector_config.rs`
- `crates/via-db/src/models/connector_secret.rs`
- `crates/via-db/src/models/pipeline_edge.rs`
- `crates/via-db/src/models/message_log.rs`
- `crates/via-db/src/models/error_queue.rs`
- `crates/via-db/src/queries/mod.rs`
- `crates/via-db/src/queries/users.rs`
- `crates/via-db/src/queries/pipelines.rs`
- `crates/via-db/migrations/001_initial.sql`

### Modified Files
- `Cargo.toml` (workspace root) — descomentar `"crates/via-db"`

### Commands
- Build: `cargo build -p via-db`
- Test: `DATABASE_URL=postgresql://via:dev@localhost:5432/via cargo test -p via-db`
- Lint: `cargo clippy -p via-db -- -D warnings`
- Docs: `cargo doc -p via-db --no-deps`
- Migrate: `DATABASE_URL=... sqlx migrate run --source crates/via-db/migrations`

---

## Instructions for Claude During Implementation

1. Trabajar en **una sub-tarea a la vez**. Marcar `- [x]` al completar.
2. Ejecutar verificación de cada tarea padre antes de continuar.
3. `via-db` NO debe importar `hl7-mllp` ni ningún connector crate.
4. `via-db` puede importar `via-core` si se necesita, pero en esta sesión los modelos
   son tipos propios (no re-usar `MessagePayload` de via-core — los modelos de BD son
   representaciones de filas, no del bus de mensajes).
5. Glenn corre los comandos `cargo` y `sqlx` en su propio terminal y pega los resultados.
6. Los tests de integración están anotados con `#[ignore]` por defecto para que
   `cargo test -p via-db` pase en CI sin DB. Se ejecutan con
   `cargo test -p via-db -- --include-ignored` cuando hay PostgreSQL disponible.

---

## Tasks

- [ ] 0.0 Scaffold del crate
  - [ ] 0.1 Crear branch: `git checkout -b feature/via-db`
  - [ ] 0.2 Crear directorio: `mkdir -p crates/via-db/src/models crates/via-db/src/queries crates/via-db/migrations`
  - [ ] 0.3 Crear `crates/via-db/Cargo.toml`:
    ```toml
    [package]
    name = "via-db"
    version = "0.1.0"
    edition = "2021"
    description = "SQLx database layer and migrations for the Vía platform"

    [dependencies]
    sqlx = { version = "0.7", features = [
        "runtime-tokio-native-tls", "postgres",
        "uuid", "chrono", "json", "macros"
    ] }
    uuid = { version = "1", features = ["v4", "serde"] }
    chrono = { version = "0.4", features = ["serde"] }
    serde = { version = "1", features = ["derive"] }
    serde_json = "1"
    thiserror = "1"

    [dev-dependencies]
    tokio = { version = "1", features = ["full"] }
    ```
  - [ ] 0.4 Descomentar `"crates/via-db"` en `[workspace.members]` del `Cargo.toml` raíz.
  - [ ] 0.5 Crear `crates/via-db/src/lib.rs` vacío (solo `// via-db`).
  - [ ] ✅ Verificación: `cargo build -p via-db`

- [ ] 1.0 Migración inicial
  - [ ] 1.1 Crear `crates/via-db/migrations/001_initial.sql` con el schema completo de SDD §8,
    aplicando estos cambios:
    - `message_logs`: cambiar PK a `PRIMARY KEY (id, logged_at)` (requerido por particionado)
    - `connector_secrets`: agregar `UNIQUE (connector_id, key_name)`
    - Actualizar partición a `message_logs_2026_05` (ya presente en SDD, confirmar rango correcto)
    - Agregar índices: `idx_pipelines_created_by`, `idx_connector_configs_pipeline_id`,
      `idx_message_logs_pipeline_id`, `idx_error_queue_pipeline_id`, `idx_error_queue_next_retry`
  - [ ] ✅ Verificación: El archivo es SQL válido (revisión manual / `psql --dry-run` si disponible)

- [ ] 2.0 DbError
  - [ ] 2.1 Crear `crates/via-db/src/error.rs`:
    ```rust
    #[derive(Debug, thiserror::Error)]
    pub enum DbError {
        #[error(transparent)]
        Sqlx(#[from] sqlx::Error),
        #[error("record not found")]
        NotFound,
        #[error("conflict: {0}")]
        Conflict(String),
    }
    ```
  - [ ] 2.2 En `lib.rs`: `pub mod error; pub use error::DbError;`
  - [ ] ✅ Verificación: `cargo build -p via-db`

- [ ] 3.0 Pool
  - [ ] 3.1 Crear `crates/via-db/src/pool.rs`:
    ```rust
    use crate::DbError;
    pub type DbPool = sqlx::PgPool;

    pub async fn connect(database_url: &str) -> Result<DbPool, DbError> {
        sqlx::postgres::PgPoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await
            .map_err(DbError::Sqlx)
    }
    ```
  - [ ] 3.2 En `lib.rs`: `pub mod pool; pub use pool::{connect, DbPool};`
  - [ ] ✅ Verificación: `cargo build -p via-db`

- [ ] 4.0 Modelos
  - [ ] 4.1 Crear `crates/via-db/src/models/user.rs`:
    - `pub struct User { id: Uuid, email: String, password_hash: String, role: String, created_at: Option<DateTime<Utc>> }`
    - `#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]`
  - [ ] 4.2 Crear `crates/via-db/src/models/pipeline.rs`:
    - `pub struct Pipeline { id, name, description: Option<String>, status, canvas_state: serde_json::Value, created_by: Option<Uuid>, created_at: Option<DateTime<Utc>>, updated_at: Option<DateTime<Utc>> }`
    - `#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]`
  - [ ] 4.3 Crear `crates/via-db/src/models/connector_config.rs`:
    - `pub struct ConnectorConfig { id, pipeline_id: Option<Uuid>, node_id, connector_type, config: serde_json::Value, position_x: Option<f64>, position_y: Option<f64>, created_at: Option<DateTime<Utc>> }`
    - `#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]`
  - [ ] 4.4 Crear `crates/via-db/src/models/connector_secret.rs`:
    - `pub struct ConnectorSecret { id, connector_id: Option<Uuid>, key_name, encrypted_value, created_at: Option<DateTime<Utc>> }`
    - `#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]`
  - [ ] 4.5 Crear `crates/via-db/src/models/pipeline_edge.rs`:
    - `pub struct PipelineEdge { id, pipeline_id: Option<Uuid>, source_node, target_node, edge_id }`
    - `#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]`
  - [ ] 4.6 Crear `crates/via-db/src/models/message_log.rs`:
    - `pub struct MessageLog { id, pipeline_id, message_id, source_connector: Option<String>, dest_connector: Option<String>, status, error_details: Option<String>, processing_ms: Option<i32>, payload_hash: Option<String>, logged_at: Option<DateTime<Utc>> }`
    - `#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]`
  - [ ] 4.7 Crear `crates/via-db/src/models/error_queue.rs`:
    - `pub struct ErrorQueueItem { id, pipeline_id: Option<Uuid>, message_id, error_type, error_msg: Option<String>, payload: Option<serde_json::Value>, retry_count: Option<i32>, max_retries: Option<i32>, next_retry: Option<DateTime<Utc>>, created_at: Option<DateTime<Utc>> }`
    - `#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]`
  - [ ] 4.8 Crear `crates/via-db/src/models/mod.rs` con re-exports de todos los modelos.
  - [ ] 4.9 En `lib.rs`: `pub mod models; pub use models::*;` (o re-exports individuales).
  - [ ] ✅ Verificación: `cargo build -p via-db`

- [ ] 5.0 Queries — usuarios
  - [ ] 5.1 Crear `crates/via-db/src/queries/users.rs` con:
    - `pub async fn find_by_email(pool: &DbPool, email: &str) -> Result<Option<User>, DbError>`
    - `pub async fn create(pool: &DbPool, email: &str, password_hash: &str, role: &str) -> Result<User, DbError>`
  - [ ] 5.2 Tests de integración en `#[cfg(test)]` marcados `#[ignore]`:
    - `create_and_find_user`: crea usuario, lo busca por email, verifica campos.
    - `find_by_email_returns_none_for_unknown`: busca email que no existe, espera `Ok(None)`.
  - [ ] ✅ Verificación: `cargo build -p via-db`

- [ ] 6.0 Queries — pipelines
  - [ ] 6.1 Crear `crates/via-db/src/queries/pipelines.rs` con:
    - `pub async fn list(pool: &DbPool) -> Result<Vec<Pipeline>, DbError>`
    - `pub async fn get(pool: &DbPool, id: Uuid) -> Result<Option<Pipeline>, DbError>`
    - `pub async fn create(pool: &DbPool, name: &str, description: Option<&str>, created_by: Option<Uuid>) -> Result<Pipeline, DbError>`
    - `pub async fn update_canvas(pool: &DbPool, id: Uuid, canvas_state: serde_json::Value) -> Result<Pipeline, DbError>`
    - `pub async fn update_status(pool: &DbPool, id: Uuid, status: &str) -> Result<Pipeline, DbError>`
    - `pub async fn delete(pool: &DbPool, id: Uuid) -> Result<(), DbError>`
  - [ ] 6.2 Tests de integración en `#[cfg(test)]` marcados `#[ignore]`:
    - `create_and_list_pipeline`: crea pipeline, lista, verifica que aparece.
    - `update_canvas_roundtrip`: crea pipeline, actualiza `canvas_state`, recupera, verifica JSON.
    - `delete_pipeline`: crea pipeline, lo borra, verifica que `get()` retorna `Ok(None)`.
  - [ ] 6.3 Crear `crates/via-db/src/queries/mod.rs` con `pub mod users; pub mod pipelines;`
  - [ ] 6.4 En `lib.rs`: `pub mod queries;`
  - [ ] ✅ Verificación: `cargo build -p via-db`

- [ ] 7.0 Quality pass + commit
  - [ ] 7.1 `cargo clippy -p via-db -- -D warnings`
  - [ ] 7.2 `cargo doc -p via-db --no-deps`
  - [ ] 7.3 `cargo test -p via-db` (unit tests — pasan sin DB)
  - [ ] 7.4 Con Docker: `docker compose up -d db` → `DATABASE_URL=postgresql://via:dev@localhost:5432/via cargo test -p via-db -- --include-ignored`
  - [ ] 7.5 Verificar independencia: `grep -r "hl7.mllp\|via-conn\|via-api\|via-executor" crates/via-db/`
  - [ ] 7.6 Verificar migración aplica limpia: `DATABASE_URL=... sqlx migrate run --source crates/via-db/migrations`
  - [ ] 7.7 Commit:
    ```
    git commit -m "feat(via-db): PostgreSQL schema, SQLx migrations, models, user/pipeline queries"
    ```
  - [ ] ✅ Verificación final: `cargo build --workspace`
