# Tasks: via-core

**Spec:** `Via-SDD-MVP-v1.0.md` §7 (no PRD needed — SDD §7 is the complete spec)
**Crate path:** `crates/via-core/`
**Sesión de desarrollo:** Sesión 1 (SDD §16.2)
**Todos los connectors dependen de este crate.**

### Tipos no definidos en el SDD — decisiones tomadas

**`ConnectorError`** — enum semántico para que el executor pueda diferenciar errores:
```rust
pub enum ConnectorError {
    Config(String),       // campo inválido, schema no cumplido
    Connection(String),   // no se pudo conectar al sistema externo
    Processing(String),   // error durante process()
    Validation(String),   // validate() falló
}
```

**`PipelineContext`** — mínimo para MVP:
```rust
pub struct PipelineContext {
    pub pipeline_id: Uuid,
    pub execution_id: Uuid,  // único por run, para correlacionar logs
}
```

---

## Relevant Files

### New Files
- `crates/via-core/Cargo.toml` — dependencias: async-trait, serde, serde_json, uuid, chrono, thiserror.
- `crates/via-core/src/lib.rs` — re-exports de todos los tipos públicos.
- `crates/via-core/src/error.rs` — `ConnectorError` enum.
- `crates/via-core/src/message.rs` — `MessageMetadata`, `MessagePayload`.
- `crates/via-core/src/config.rs` — `ConnectorConfig`.
- `crates/via-core/src/context.rs` — `PipelineContext`.
- `crates/via-core/src/connector.rs` — `Connector` trait con `#[async_trait]`.

### Modified Files
- `Cargo.toml` (workspace root) — descomentar `"crates/via-core"` en `[workspace.members]`.

### Notes
- Tests unitarios dentro de cada archivo fuente en `#[cfg(test)]`.
- `via-core` NO debe depender de `hl7-mllp` ni de ningún otro crate del workspace.
- Comandos:
  - Build: `cargo build -p via-core`
  - Test: `cargo test -p via-core`
  - Lint: `cargo clippy -p via-core -- -D warnings`
  - Docs: `cargo doc -p via-core --no-deps`

---

## Instructions for Claude During Implementation

1. Trabajar en **una sub-tarea a la vez**. Marcar `- [x]` al completar.
2. Ejecutar la verificación de cada tarea padre antes de continuar.
3. `via-core` es el contrato del que depende todo el sistema — ningún tipo público debe cambiar sin motivo después de esta sesión.
4. El trait `Connector` debe ser **object-safe**: verificar que `Box<dyn Connector>` compila.
5. Glenn corre los comandos `cargo` en su propio terminal y pega los resultados.

---

## Tasks

- [ ] 0.0 Scaffold del crate
  - [ ] 0.1 Crear branch: `git checkout -b feature/via-core`
  - [ ] 0.2 Confirmar árbol limpio: `git status`
  - [ ] 0.3 Crear directorio: `mkdir -p crates/via-core/src`
  - [ ] 0.4 Crear `crates/via-core/Cargo.toml`:
    ```toml
    [package]
    name = "via-core"
    version = "0.1.0"
    edition = "2021"
    description = "Core connector trait and shared types for the Vía platform"

    [dependencies]
    async-trait = "0.1"
    serde = { version = "1", features = ["derive"] }
    serde_json = "1"
    uuid = { version = "1", features = ["v4", "serde"] }
    chrono = { version = "0.4", features = ["serde"] }
    thiserror = "1"
    ```
  - [ ] 0.5 Descomentar `"crates/via-core"` en `[workspace.members]` del `Cargo.toml` raíz.
  - [ ] 0.6 Crear `crates/via-core/src/lib.rs` vacío (solo `// via-core`).
  - [ ] ✅ Verificación: `cargo build -p via-core`

- [ ] 1.0 ConnectorError
  - [ ] 1.1 Crear `crates/via-core/src/error.rs`.
  - [ ] 1.2 Definir `ConnectorError` con `#[derive(Debug, thiserror::Error)]` y las variantes:
    - `#[error("connector config error: {0}")] Config(String)`
    - `#[error("connection error: {0}")] Connection(String)`
    - `#[error("processing error: {0}")] Processing(String)`
    - `#[error("validation error: {0}")] Validation(String)`
  - [ ] 1.3 Agregar helpers de construcción a `impl ConnectorError`:
    - `pub fn config(msg: impl Into<String>) -> Self`
    - `pub fn connection(msg: impl Into<String>) -> Self`
    - `pub fn processing(msg: impl Into<String>) -> Self`
    - `pub fn validation(msg: impl Into<String>) -> Self`
  - [ ] 1.4 En `lib.rs`: `pub mod error; pub use error::ConnectorError;`
  - [ ] ✅ Verificación: `cargo build -p via-core`

- [ ] 2.0 MessageMetadata + MessagePayload
  - [ ] 2.1 Crear `crates/via-core/src/message.rs`.
  - [ ] 2.2 Definir `MessageMetadata` con `#[derive(Debug, Clone, Serialize, Deserialize)]`:
    - `pub source_protocol: String`
    - `pub original_message_type: Option<String>`
    - `pub processing_steps: Vec<String>`
    - `pub tags: std::collections::HashMap<String, String>`
  - [ ] 2.3 Agregar `impl MessageMetadata`:
    - `pub fn new(source_protocol: impl Into<String>) -> Self` — crea con campos vacíos
    - `pub fn with_message_type(mut self, t: impl Into<String>) -> Self` — builder
    - `pub fn add_step(&mut self, step: impl Into<String>)` — registra un paso de procesamiento
  - [ ] 2.4 Definir `MessagePayload` con `#[derive(Debug, Clone, Serialize, Deserialize)]`:
    - `pub message_id: uuid::Uuid`
    - `pub pipeline_id: uuid::Uuid`
    - `pub source_connector: String`
    - `pub ingested_at: chrono::DateTime<chrono::Utc>`
    - `pub payload: serde_json::Value`
    - `pub metadata: MessageMetadata`
  - [ ] 2.5 Agregar `impl MessagePayload`:
    - `pub fn new(pipeline_id: Uuid, source_connector: impl Into<String>, payload: Value, metadata: MessageMetadata) -> Self` — genera `message_id` con `Uuid::new_v4()` e `ingested_at` con `Utc::now()`
  - [ ] 2.6 En `lib.rs`: `pub mod message; pub use message::{MessageMetadata, MessagePayload};`
  - [ ] ✅ Verificación: `cargo build -p via-core`

- [ ] 3.0 ConnectorConfig + PipelineContext
  - [ ] 3.1 Crear `crates/via-core/src/config.rs`.
  - [ ] 3.2 Definir `ConnectorConfig` con `#[derive(Debug, Clone, Serialize, Deserialize)]`:
    - `pub connector_id: uuid::Uuid`
    - `pub connector_type: String`
    - `pub config: serde_json::Value`
  - [ ] 3.3 Agregar `impl ConnectorConfig`:
    - `pub fn new(connector_type: impl Into<String>, config: Value) -> Self` — genera `connector_id` con `Uuid::new_v4()`
  - [ ] 3.4 Crear `crates/via-core/src/context.rs`.
  - [ ] 3.5 Definir `PipelineContext` con `#[derive(Debug, Clone)]`:
    - `pub pipeline_id: uuid::Uuid`
    - `pub execution_id: uuid::Uuid`
  - [ ] 3.6 Agregar `impl PipelineContext`:
    - `pub fn new(pipeline_id: Uuid) -> Self` — genera `execution_id` con `Uuid::new_v4()`
  - [ ] 3.7 En `lib.rs`: módulos + re-exports para `ConnectorConfig` y `PipelineContext`.
  - [ ] ✅ Verificación: `cargo build -p via-core`

- [ ] 4.0 Connector trait
  - [ ] 4.1 Crear `crates/via-core/src/connector.rs`.
  - [ ] 4.2 Definir el trait con `#[async_trait::async_trait]`:
    ```rust
    #[async_trait::async_trait]
    pub trait Connector: Send + Sync {
        fn connector_type(&self) -> &'static str;
        fn config_schema(&self) -> serde_json::Value;
        fn output_schema(&self) -> Option<serde_json::Value>;
        async fn validate(&self, config: &ConnectorConfig) -> Result<(), ConnectorError>;
        async fn process(
            &self,
            config: &ConnectorConfig,
            input: Option<MessagePayload>,
            ctx: &PipelineContext,
        ) -> Result<Option<MessagePayload>, ConnectorError>;
    }
    ```
  - [ ] 4.3 Agregar test de object-safety en `#[cfg(test)]` dentro del mismo archivo:
    ```rust
    // Si este código compila, el trait es object-safe con async-trait.
    fn _assert_object_safe(_: Box<dyn Connector>) {}
    ```
  - [ ] 4.4 En `lib.rs`: `pub mod connector; pub use connector::Connector;`
  - [ ] ✅ Verificación: `cargo build -p via-core`

- [ ] 5.0 Tests + quality pass + commit
  - [ ] 5.1 Agregar tests unitarios en `src/message.rs` `#[cfg(test)]`:
    - `payload_new_generates_unique_ids`: dos llamadas a `MessagePayload::new()` producen `message_id` distintos.
    - `metadata_add_step`: `add_step()` acumula pasos en `processing_steps`.
  - [ ] 5.2 Agregar test en `src/connector.rs` `#[cfg(test)]`:
    - `mock_connector_implements_trait`: definir un `MockConnector` inline que implemente `Connector`, instanciar como `Box<dyn Connector>`, llamar `connector_type()`. Verifica que el trait funciona end-to-end.
  - [ ] 5.3 Ejecutar en terminal: `cargo clippy -p via-core -- -D warnings` — resolver cualquier warning.
  - [ ] 5.4 Ejecutar en terminal: `cargo doc -p via-core --no-deps` — sin missing doc warnings.
  - [ ] 5.5 Ejecutar en terminal: `cargo test -p via-core` — todos los tests verdes.
  - [ ] 5.6 Verificar independencia: `grep -r "hl7.mllp\|via-conn\|via-api\|via-db" crates/via-core/` — debe retornar vacío.
  - [ ] 5.7 Commit:
    ```
    git commit -m "feat(via-core): Connector trait, MessagePayload, ConnectorError, PipelineContext"
    ```
  - [ ] ✅ Verificación final: `cargo build --workspace`
