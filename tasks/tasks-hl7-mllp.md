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

- [x] 0.0 Scaffold del crate en el workspace
  - [x] 0.1 Crear branch: `git checkout -b feature/hl7-mllp`
  - [x] 0.2 Confirmar árbol limpio: `git status`
  - [x] 0.3 Crear directorio: `mkdir -p crates/hl7-mllp/src`
  - [x] 0.4 Crear `crates/hl7-mllp/Cargo.toml` con el siguiente contenido:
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
  - [x] 0.5 Agregar `"crates/hl7-mllp"` al array `[workspace.members]` en `Cargo.toml` raíz.
  - [x] 0.6 Crear `crates/hl7-mllp/src/lib.rs` con contenido vacío (solo un comentario `// hl7-mllp`).
  - [x] ✅ Verificación: `cargo build -p hl7-mllp` — debe compilar sin errores.

- [x] 1.0 MllpError — tipos de error públicos
  - [x] 1.1 Crear `crates/hl7-mllp/src/error.rs`.
  - [x] 1.2 Definir `MllpError` con `#[derive(Debug, thiserror::Error)]` y las variantes:
    - `#[error(transparent)] Io(#[from] std::io::Error)`
    - `#[error("invalid MLLP frame: expected VT (0x0B) as first byte")] InvalidFrame`
    - `#[error("connection reset mid-frame")] ConnectionReset`
    - `#[error("frame size {size} exceeds maximum {max}")] FrameTooLarge { size: usize, max: usize }`
  - [x] 1.3 En `src/lib.rs`, agregar `pub mod error;` y `pub use error::MllpError;`.
  - [x] ✅ Verificación: `cargo build -p hl7-mllp` — compila sin errores ni warnings.

- [x] 2.0 MllpCodec — Decoder + Encoder
  - [x] 2.1 Crear `crates/hl7-mllp/src/codec.rs`.
  - [x] 2.2 Definir constantes públicas: `VT`, `FS`, `CR`.
  - [x] 2.3 Definir `MllpCodecConfig` con `max_frame_size: usize` (default 1 MiB).
  - [x] 2.4 Definir `MllpCodec` con constructor `new(config)` e `impl Default`.
  - [x] 2.5 Implementar `tokio_util::codec::Decoder for MllpCodec`.
  - [x] 2.6 Implementar `tokio_util::codec::Encoder<Bytes> for MllpCodec`.
  - [x] 2.7 Re-exports en `src/lib.rs`.
  - [x] 2.8 6 tests unitarios en `src/codec.rs` — todos verdes.
  - [x] ✅ Verificación: `cargo test -p hl7-mllp --lib` — 6/6 passed.

- [x] 3.0 MllpServer + MllpConnection
  - [x] 3.1 Crear `crates/hl7-mllp/src/server.rs`.
  - [x] 3.2 Definir `MllpConnection<S>` genérico sobre `AsyncRead + AsyncWrite + Unpin`.
  - [x] 3.3 Implementar `recv() -> Result<Option<Bytes>, MllpError>`.
  - [x] 3.4 Implementar `send(payload: Bytes) -> Result<(), MllpError>`.
  - [x] 3.5 Implementar `peer_addr() -> SocketAddr`.
  - [x] 3.6 Definir `MllpServer { listener: TcpListener }`.
  - [x] 3.7 Implementar `MllpServer::bind(addr)`.
  - [x] 3.8 Implementar `MllpServer::accept()`.
  - [x] 3.9 Implementar `MllpServer::local_addr()`.
  - [x] 3.10 Re-exports en `src/lib.rs`.
  - [x] ✅ Verificación: `cargo build -p hl7-mllp` — sin errores ni warnings.

- [x] 4.0 Tests de integración — TCP real
  - [x] 4.1 `[dev-dependencies]` tokio ya presente en Cargo.toml.
  - [x] 4.2 Crear `crates/hl7-mllp/tests/integration.rs`.
  - [x] 4.3 `recv_valid_frame` — ok.
  - [x] 4.4 `send_ack_roundtrip` — ok.
  - [x] 4.5 `clean_close_returns_none` — ok.
  - [x] 4.6 `mid_frame_drop_returns_error` — ok.
  - [x] 4.7 `two_concurrent_connections_have_distinct_peer_addrs` — ok.
  - [x] ✅ Verificación: `cargo test -p hl7-mllp` — 15/15 passed (6 unit + 5 integration + 4 doctest).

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
