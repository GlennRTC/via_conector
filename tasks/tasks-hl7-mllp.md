# Tasks: hl7-mllp

**PRD:** `tasks/prd-hl7-mllp.md`
**Crate path:** `crates/hl7-mllp/`
**Prerrequisito:** El workspace `via/Cargo.toml` ya existe (Sesión 0 del SDD).
Si no existe aún, completar el scaffold del workspace antes de iniciar estas tareas.

---

## Relevant Files

### New Files
- `crates/hl7-mllp/Cargo.toml` — Manifiesto del crate con dependencias permitidas.
- `crates/hl7-mllp/src/lib.rs` — Punto de entrada público: re-exports de todos los tipos públicos.
- `crates/hl7-mllp/src/error.rs` — Enum `MllpError` con todas las variantes.
- `crates/hl7-mllp/src/codec.rs` — `MllpCodecConfig`, `MllpCodec`, constantes VT/FS/CR, impl `Decoder` + `Encoder<Bytes>`.
- `crates/hl7-mllp/src/server.rs` — `MllpServer` (TcpListener wrapper) y `MllpConnection<S>` (recv/send).
- `crates/hl7-mllp/tests/integration.rs` — Tests de integración end-to-end con TCP real.

### Modified Files
- `Cargo.toml` (workspace root) — Agregar `"crates/hl7-mllp"` a `[workspace.members]`.

### Notes
- Tests unitarios van en módulos `#[cfg(test)]` dentro de cada archivo fuente.
- Tests de integración van en `crates/hl7-mllp/tests/integration.rs` (Rust los trata como crate separado — acceden solo a la API pública).
- Comandos del proyecto (de `CLAUDE.md`):
  - Build: `cargo build -p hl7-mllp`
  - Test: `cargo test -p hl7-mllp`
  - Lint: `cargo clippy -p hl7-mllp -- -D warnings`
  - Docs: `cargo doc -p hl7-mllp`

---

## Instructions for Claude During Implementation

**IMPORTANT — Leer antes de iniciar cualquier tarea:**

1. Trabajar en **una sub-tarea a la vez**. No adelantarse.
2. Al completar cada sub-tarea, **marcarla** cambiando `- [ ]` a `- [x]`.
3. Al completar cada tarea padre, **ejecutar el comando de verificación** antes de continuar.
4. Si una verificación falla, **resolver el problema antes** de pasar a la siguiente tarea padre.
5. Si algo no coincide con lo esperado (archivo faltante, API diferente), **detener y reportar** — no adivinar.
6. Cambios **pequeños y enfocados** — no refactorizar código no relacionado.
7. `hl7-mllp` NO debe importar ningún crate `via-*`. Si aparece una necesidad de hacerlo, detener y reportar.

---

## Tasks

- [ ] 0.0 Scaffold del crate en el workspace
  - [ ] 0.1 Crear branch: `git checkout -b feature/hl7-mllp`
  - [ ] 0.2 Confirmar árbol limpio: `git status`
  - [ ] 0.3 Crear directorio: `mkdir -p crates/hl7-mllp/src`
  - [ ] 0.4 Crear `crates/hl7-mllp/Cargo.toml` con el siguiente contenido:
    ```toml
    [package]
    name = "hl7-mllp"
    version = "0.1.0"
    edition = "2021"
    description = "Async MLLP transport for HL7 v2 over TCP (tokio)"
    license = "MIT OR Apache-2.0"

    [dependencies]
    tokio = { version = "1", features = ["full"] }
    tokio-util = { version = "0.7", features = ["codec"] }
    bytes = "1"
    thiserror = "1"
    ```
  - [ ] 0.5 Agregar `"crates/hl7-mllp"` al array `[workspace.members]` en `Cargo.toml` raíz.
  - [ ] 0.6 Crear `crates/hl7-mllp/src/lib.rs` con contenido vacío (solo un comentario `// hl7-mllp`).
  - [ ] ✅ Verificación: `cargo build -p hl7-mllp` — debe compilar sin errores.

- [ ] 1.0 MllpError — tipos de error públicos
  - [ ] 1.1 Crear `crates/hl7-mllp/src/error.rs`.
  - [ ] 1.2 Definir `MllpError` con `#[derive(Debug, thiserror::Error)]` y las variantes:
    - `#[error(transparent)] Io(#[from] std::io::Error)`
    - `#[error("invalid MLLP frame: expected VT (0x0B) as first byte")] InvalidFrame`
    - `#[error("connection reset mid-frame")] ConnectionReset`
    - `#[error("frame size {size} exceeds maximum {max}")] FrameTooLarge { size: usize, max: usize }`
  - [ ] 1.3 En `src/lib.rs`, agregar `pub mod error;` y `pub use error::MllpError;`.
  - [ ] ✅ Verificación: `cargo build -p hl7-mllp` — compila sin errores ni warnings.

- [ ] 2.0 MllpCodec — Decoder + Encoder
  - [ ] 2.1 Crear `crates/hl7-mllp/src/codec.rs`.
  - [ ] 2.2 Definir constantes públicas:
    ```rust
    pub const VT: u8 = 0x0B;
    pub const FS: u8 = 0x1C;
    pub const CR: u8 = 0x0D;
    ```
  - [ ] 2.3 Definir `MllpCodecConfig`:
    ```rust
    pub struct MllpCodecConfig {
        pub max_frame_size: usize,
    }
    impl Default for MllpCodecConfig {
        fn default() -> Self { Self { max_frame_size: 1_048_576 } } // 1 MB
    }
    ```
  - [ ] 2.4 Definir `pub struct MllpCodec { config: MllpCodecConfig }` con `impl MllpCodec` y constructor `pub fn new(config: MllpCodecConfig) -> Self`.
  - [ ] 2.5 Implementar `tokio_util::codec::Decoder for MllpCodec`:
    - `type Item = bytes::Bytes`
    - `type Error = MllpError`
    - Lógica: si `src` está vacío → `Ok(None)`. Si `src[0] != VT` → `Err(InvalidFrame)`. Buscar `FS` seguido de `CR` en el resto del buffer. Si no se encuentra → `Ok(None)`. Si el payload supera `max_frame_size` → `Err(FrameTooLarge)`. Si se encuentra: avanzar buffer (consumir `VT` + payload + `FS` + `CR`), retornar payload como `Bytes`.
  - [ ] 2.6 Implementar `tokio_util::codec::Encoder<bytes::Bytes> for MllpCodec`:
    - `type Error = MllpError`
    - Lógica: escribir `VT`, luego el payload, luego `FS`, luego `CR` en `dst`.
  - [ ] 2.7 En `src/lib.rs` agregar `pub mod codec;` y `pub use codec::{MllpCodec, MllpCodecConfig, VT, FS, CR};`.
  - [ ] 2.8 Agregar tests unitarios en `src/codec.rs` dentro de `#[cfg(test)] mod tests`:
    - `decode_valid_frame`: buffer `[VT, b'A', b'B', FS, CR]` → `Ok(Some(Bytes::from("AB")))`.
    - `decode_partial_frame`: buffer `[VT, b'A', b'B']` → `Ok(None)`, buffer no consumido.
    - `decode_invalid_first_byte`: buffer `[b'X', ...]` → `Err(MllpError::InvalidFrame)`.
    - `decode_frame_too_large`: buffer con payload > `max_frame_size` → `Err(MllpError::FrameTooLarge { .. })`.
    - `encode_wraps_payload`: payload `b"MSH|..."` → output inicia con `VT`, termina con `FS, CR`, medio es el payload.
    - `encode_decode_roundtrip`: encode seguido de decode recupera el payload original.
  - [ ] ✅ Verificación: `cargo test -p hl7-mllp --lib` — todos los tests verdes.

- [ ] 3.0 MllpServer + MllpConnection
  - [ ] 3.1 Crear `crates/hl7-mllp/src/server.rs`.
  - [ ] 3.2 Definir `MllpConnection<S>` genérico sobre el stream:
    ```rust
    use tokio_util::codec::Framed;
    pub struct MllpConnection<S = tokio::net::TcpStream>
    where S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
    {
        framed: Framed<S, MllpCodec>,
        peer: std::net::SocketAddr,
    }
    ```
  - [ ] 3.3 Implementar `MllpConnection::recv(&mut self) -> Result<Option<bytes::Bytes>, MllpError>`:
    - Usar `futures::StreamExt::next(&mut self.framed).await`
    - `None` → `Ok(None)` (cierre limpio)
    - `Some(Ok(bytes))` → `Ok(Some(bytes))`
    - `Some(Err(e))` → `Err(e)`
    - Agregar `futures-util` a dependencias si es necesario, o usar `tokio_stream`.
  - [ ] 3.4 Implementar `MllpConnection::send(&mut self, payload: bytes::Bytes) -> Result<(), MllpError>`:
    - Usar `futures::SinkExt::send(&mut self.framed, payload).await`
  - [ ] 3.5 Implementar `MllpConnection::peer_addr(&self) -> std::net::SocketAddr` que retorna `self.peer`.
  - [ ] 3.6 Definir `MllpServer`:
    ```rust
    pub struct MllpServer {
        listener: tokio::net::TcpListener,
    }
    ```
  - [ ] 3.7 Implementar `MllpServer::bind(addr: impl tokio::net::ToSocketAddrs) -> Result<Self, MllpError>`:
    - `tokio::net::TcpListener::bind(addr).await.map(|l| Self { listener: l }).map_err(MllpError::Io)`
  - [ ] 3.8 Implementar `MllpServer::accept(&self) -> Result<MllpConnection, MllpError>`:
    - `self.listener.accept().await` → `(stream, peer_addr)`
    - Construir `MllpConnection { framed: Framed::new(stream, MllpCodec::new(Default::default())), peer: peer_addr }`
  - [ ] 3.9 Implementar `MllpServer::local_addr(&self) -> Result<std::net::SocketAddr, MllpError>` (útil para tests con puerto 0).
  - [ ] 3.10 En `src/lib.rs` agregar `pub mod server;` y `pub use server::{MllpServer, MllpConnection};`.
  - [ ] ✅ Verificación: `cargo build -p hl7-mllp` — compila sin errores ni warnings.

- [ ] 4.0 Tests de integración — TCP real
  - [ ] 4.1 Agregar a `crates/hl7-mllp/Cargo.toml`:
    ```toml
    [dev-dependencies]
    tokio = { version = "1", features = ["full", "test-util"] }
    ```
  - [ ] 4.2 Crear `crates/hl7-mllp/tests/integration.rs`.
  - [ ] 4.3 Test `recv_valid_frame`: Bind server en `127.0.0.1:0`. Conectar cliente `TcpStream`. Cliente envía `[VT] + b"MSH|^~\\&|..." + [FS, CR]`. Server llama `recv()`. Verificar que el payload retornado es `b"MSH|^~\\&|..."` sin bytes de framing.
  - [ ] 4.4 Test `send_ack_roundtrip`: Continuar desde 4.3. Server llama `send(Bytes::from("MSH|ACK"))`. Cliente lee del stream. Verificar que recibe `[VT] + b"MSH|ACK" + [FS, CR]`.
  - [ ] 4.5 Test `clean_close_returns_none`: Cliente cierra su lado de la conexión (`drop(stream)`). Server llama `recv()`. Verificar que retorna `Ok(None)`.
  - [ ] 4.6 Test `mid_frame_drop_returns_error`: Cliente envía `[VT] + b"MSH|..."` (sin `FS+CR`) y luego cierra la conexión. Server llama `recv()`. Verificar que retorna `Err` (no `Ok(None)`).
  - [ ] 4.7 Test `two_concurrent_connections`: Bind server. Conectar dos clientes en paralelo con `tokio::join!`. Verificar que `accept()` devuelve dos `MllpConnection` con `peer_addr()` distintos.
  - [ ] ✅ Verificación: `cargo test -p hl7-mllp` — todos los tests verdes (unitarios + integración).

- [ ] 5.0 OSS quality pass
  - [ ] 5.1 Ejecutar `cargo clippy -p hl7-mllp -- -D warnings` y resolver todos los warnings.
  - [ ] 5.2 Ejecutar `cargo doc -p hl7-mllp 2>&1 | grep "warning"` y resolver missing doc warnings.
  - [ ] 5.3 Agregar rustdoc a `MllpServer` con ejemplo de uso mínimo en `/// # Examples`.
  - [ ] 5.4 Agregar rustdoc a `MllpConnection` con descripción de `recv()` y `send()`.
  - [ ] 5.5 Agregar rustdoc a `MllpCodec` explicando el formato de framing (VT + payload + FS + CR).
  - [ ] 5.6 Agregar rustdoc a `MllpError` con descripción de cada variante.
  - [ ] 5.7 Verificar independencia de crates Vía: `grep -r "via_\|via-" crates/hl7-mllp/` — debe retornar vacío.
  - [ ] 5.8 Ejecutar suite completa final: `cargo test -p hl7-mllp` — 100% verde.
  - [ ] 5.9 Revisar diff antes de commit: `git diff main -- crates/hl7-mllp/`
  - [ ] 5.10 Commit:
    ```
    git commit -m "feat(hl7-mllp): MLLP transport codec and TCP server

    Implements MLLP framing (VT+payload+FS+CR) as tokio-util Codec.
    MllpServer accepts TCP connections; MllpConnection exposes recv/send.
    Zero dependencies on Vía crates — extractable to crates.io."
    ```
  - [ ] ✅ Verificación: `cargo build --workspace` — el workspace completo compila sin romper otros crates.
