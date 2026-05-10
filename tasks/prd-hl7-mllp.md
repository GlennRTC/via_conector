# PRD: hl7-mllp

**Crate:** `hl7-mllp`
**Workspace path:** `crates/hl7-mllp/`
**Tipo:** OSS standalone — path dep durante MVP, publicar a crates.io post-MVP
**Sesión de desarrollo:** Sesión 11 (SDD §16.2)
**Dependen de este crate:** `via-conn-hl7v2`

---

## 1. Introduction / Overview

`hl7-mllp` es un crate Rust que implementa el protocolo de transporte MLLP
(Minimum Lower Layer Protocol) para mensajes HL7 v2 sobre TCP.

MLLP es el protocolo de transporte estándar de facto para HL7 v2 en entornos
clínicos. Envuelve payloads en un framing de bytes (`VT` + payload + `FS` + `CR`)
que permite parsear un stream TCP en mensajes discretos. Sin MLLP, los sistemas
LIS/EHR no pueden intercambiar mensajes HL7 sobre TCP.

**No existe un crate Rust maduro que implemente MLLP.** Este crate llena ese hueco.

**Goal:** Proveer una librería MLLP async, tokio-nativa y de calidad producción
para el ecosistema Rust de salud — utilizable por cualquier desarrollador que
construya integraciones HL7 v2, no solo por Vía.

---

## 2. Goals

1. Implementar `MllpCodec`: decodificación y codificación de frames MLLP como `tokio_util::codec::Decoder` / `Encoder<Bytes>`
2. Exponer `MllpServer`: acepta conexiones TCP entrantes y devuelve handles `MllpConnection`
3. Cada `MllpConnection` provee:
   - Recepción async de frames decodificados (`Bytes` sin framing)
   - Envío async de respuesta: el caller provee los `Bytes` crudos (ej. ACK), el crate aplica MLLP framing y los envía
4. Errores de conexión se propagan al caller — sin recuperación silenciosa
5. Cero dependencias en crates de Vía — publicable a crates.io como librería independiente
6. Todos los tipos públicos documentados con `rustdoc` y ejemplos de uso

---

## 3. User Stories

**Desarrollador HL7 externo (audiencia OSS)**

- Como desarrollador de una aplicación HL7 v2, quiero recibir mensajes MLLP decodificados como bytes crudos, para parsear segmentos HL7 sin implementar el transporte yo mismo.
- Como desarrollador HL7, quiero enviar una respuesta (ACK) sobre la misma conexión TCP tras procesar cada mensaje, para que el sistema emisor sepa que el mensaje fue recibido y lo elimine de su cola de reenvíos.

**Usuario interno — `via-conn-hl7v2`**

- Como `via-conn-hl7v2`, quiero recibir un stream de bytes HL7 crudos desde la capa MLLP, para parsear segmentos y producir un `MessagePayload` sin re-implementar el transporte.
- Como `via-conn-hl7v2`, quiero enviar bytes de ACK (construidos según el resultado del parse — AA/AE/AR) de vuelta sobre la conexión, para que el LIS emisor sepa si el mensaje fue aceptado o rechazado.

**Edge cases**

- Como desarrollador HL7, cuando la conexión TCP cae en medio de un frame, quiero recibir un error explícito (no silencio), para poder loggearlo o reintentar en mi capa de lógica.
- Como desarrollador HL7, cuando llegan bytes que no inician con `VT (0x0B)`, quiero recibir `Err(MllpError::InvalidFrame)` para detectar misconfiguraciones de red.

---

## 4. Functional Requirements

### MllpCodec

1. El crate MUST implementar `MllpCodec` que implemente `tokio_util::codec::Decoder` y `tokio_util::codec::Encoder<Bytes>`.
2. El decoder MUST reconocer un frame MLLP como: `VT (0x0B)` + bytes de payload + `FS (0x1C)` + `CR (0x0D)`.
3. El decoder MUST retornar `Ok(None)` cuando el frame aún no está completo en el buffer — sin consumir bytes parciales.
4. El decoder MUST retornar `Err(MllpError::InvalidFrame)` cuando el primer byte recibido no es `0x0B`.
5. El encoder MUST envolver un `Bytes` payload en framing MLLP: anteponer `VT`, agregar `FS + CR`.
6. El codec MUST manejar payloads de longitud arbitraria — sin límite de buffer hardcodeado.
7. El codec SHOULD aceptar un `MllpCodecConfig { max_frame_size: usize }` para rechazar frames que excedan el límite y prevenir agotamiento de memoria por input malformado.

### MllpServer

8. El crate MUST proveer `MllpServer` que se bindee a una dirección TCP y acepte conexiones entrantes.
9. `MllpServer::bind(addr: SocketAddr) -> Result<MllpServer, MllpError>` MUST ser el constructor.
10. `MllpServer::accept() -> Result<MllpConnection, MllpError>` MUST devolver un `MllpConnection` por cada conexión TCP aceptada.
11. El server MUST soportar conexiones concurrentes — cada `MllpConnection` es independiente.
12. El server NO MUST spawnear tasks internamente — devuelve `MllpConnection` y deja que el caller decida la topología de concurrencia.

### MllpConnection

13. El crate MUST proveer `MllpConnection` representando una única conexión TCP aceptada.
14. `MllpConnection::recv() -> Result<Option<Bytes>, MllpError>` MUST retornar el siguiente payload decodificado (framing MLLP removido), o `Ok(None)` en cierre limpio de conexión.
15. `MllpConnection::send(payload: Bytes) -> Result<(), MllpError>` MUST aplicar MLLP framing al payload y escribirlo a la conexión TCP.
16. `MllpConnection` MUST exponer la dirección remota: `peer_addr() -> SocketAddr`.
17. Cuando la conexión TCP cae en medio de un frame, `recv()` MUST retornar `Err` — NO `Ok(None)` y NO silencio.

### MllpError

18. El crate MUST definir un enum público `MllpError` cubriendo como mínimo:
    - `Io(std::io::Error)` — errores TCP subyacentes
    - `InvalidFrame` — framing MLLP malformado (primer byte no es VT)
    - `ConnectionReset` — conexión caída en mitad de frame
    - `FrameTooLarge { size: usize, max: usize }` — si `MllpCodecConfig::max_frame_size` está configurado
19. `MllpError` MUST implementar `std::error::Error` y `Display`.

### Restricciones de crate

20. El crate MUST NOT depender de `via-core`, `via-api`, ni ningún otro crate del workspace de Vía.
21. Todos los tipos públicos MUST tener documentación `rustdoc` con al menos un ejemplo de uso.
22. El crate MUST compilar con `cargo clippy -- -D warnings` sin warnings.

---

## 5. Non-Goals (Out of Scope)

- **MLLP-S (TLS):** No en MVP. El diseño interno SHOULD abstraer el stream subyacente (e.g., `AsyncRead + AsyncWrite + Unpin`) para permitir una variante TLS futura sin romper la API — pero no se implementa TLS ahora.
- **Parsing de mensajes HL7:** Este crate opera solo en `Bytes` crudos. Ningún conocimiento de MSH, PID, OBR u otros segmentos HL7. El parsing pertenece a `via-conn-hl7v2`.
- **Construcción del contenido ACK:** Este crate no construye mensajes AA/AE/AR. Envía los `Bytes` que el caller provee vía `send()`.
- **Modo cliente (conexiones salientes):** MVP es solo server (listener). MLLP client outbound es trabajo futuro.
- **Queue de mensajes o lógica de retry:** Reconexión y reintento pertenecen al consumer (`via-conn-hl7v2`).
- **MLLP sobre UDP:** No es un caso de uso real; no soportado.
- **Shutdown graceful del server:** Necesario antes de Phase 4 (hardening) pero diferible a Phase 3.

---

## 6. Acceptance Criteria

### Codec — decodificación

- [ ] Dado `[0x0B] + b"MSH|..." + [0x1C, 0x0D]`, al decodificar retorna `Ok(Some(b"MSH|..."))` sin bytes de framing.
- [ ] Dado un buffer parcial `[0x0B] + b"MSH|..."` (sin `FS+CR`), al decodificar retorna `Ok(None)` y no consume bytes.
- [ ] Dado un buffer que inicia con byte distinto a `0x0B`, al decodificar retorna `Err(MllpError::InvalidFrame)`.
- [ ] Dado un frame cuyo payload supera `max_frame_size`, al decodificar retorna `Err(MllpError::FrameTooLarge)`.

### Codec — codificación

- [ ] Dado `b"MSH|..."`, al codificar el output es `[0x0B] + b"MSH|..." + [0x1C, 0x0D]`.

### Server

- [ ] `MllpServer::bind` en un puerto libre retorna `Ok(server)`.
- [ ] `MllpServer::bind` en un puerto ya ocupado retorna `Err`.
- [ ] Dos clientes TCP concurrentes al mismo server generan dos `MllpConnection` independientes.

### Connection

- [ ] Un cliente que envía un frame MLLP válido es recibido via `recv()` con el payload correctamente limpio de framing.
- [ ] Después de recibir un frame, `send(ack_bytes)` entrega bytes MLLP-framed al cliente.
- [ ] Cuando el cliente cierra la conexión limpiamente, `recv()` retorna `Ok(None)`.
- [ ] Cuando el cliente cae en medio de un frame, `recv()` retorna `Err` (no `Ok(None)`).
- [ ] `peer_addr()` retorna la dirección IP:puerto del cliente conectado.

### Calidad OSS

- [ ] `cargo test -p hl7-mllp` pasa con cero fallos.
- [ ] `cargo clippy -p hl7-mllp -- -D warnings` sin warnings.
- [ ] `cargo doc -p hl7-mllp` sin missing doc warnings en items públicos.
- [ ] `via-conn-hl7v2` puede implementarse usando solo la interfaz pública de `hl7-mllp` sin workarounds.

---

## 7. Technical Considerations

### Dependencias permitidas

```toml
tokio = { version = "1", features = ["full"] }
tokio-util = { version = "0.7", features = ["codec"] }
bytes = "1"
thiserror = "1"
```

Nada más. Especialmente: no `via-*`.

### Extensibilidad para TLS futura (MLLP-S)

`MllpConnection` SHOULD ser genérica sobre el stream subyacente donde sea práctico:

```rust
pub struct MllpConnection<S = tokio::net::TcpStream>
where
    S: AsyncRead + AsyncWrite + Unpin,
{ ... }
```

Esto permite que `MllpTlsConnection` sea simplemente `MllpConnection<TlsStream<TcpStream>>` sin cambios en `MllpCodec` ni en `recv()`/`send()`.

### Buffering de frames parciales

`tokio-util` `FramedRead` maneja frames parciales automáticamente via `BytesMut`. El método `decode()` retorna `Ok(None)` para señalar "necesito más datos" — el buffer no se consume. Este es el patrón estándar y DEBE usarse en lugar de buffering manual.

### Modelo de concurrencia

`MllpServer` no spawnea tasks. El caller (`via-conn-hl7v2`) recibe un `MllpConnection` y decide si procesarlo en un nuevo `tokio::spawn` o inline. Separación limpia de responsabilidades.

### ACK — sin automatización

El crate NO envía bytes automáticamente después de recibir un frame. El consumer llama `connection.send(ack_bytes)` explícitamente. Esto hace el crate correcto para cualquier flujo MLLP, no solo para ACKs HL7.

---

## 8. Success Metrics

- `cargo test -p hl7-mllp` — 100% tests verdes
- `cargo clippy -p hl7-mllp -- -D warnings` — cero warnings
- Test de integración end-to-end: cliente Rust TCP envía frame MLLP válido → server recibe payload decodificado → server envía ACK MLLP-framed → cliente lo recibe correctamente
- `via-conn-hl7v2` (Sesión 12) se implementa consumiendo solo la interfaz pública de `hl7-mllp` sin modificaciones al crate

---

## 9. Open Questions

- **`max_frame_size` default**: ¿Cuál es un valor razonable? HL7 v2 típico es < 100KB; mensajes con attachments pueden ser mayores. Sugerido: `1MB` como default configurable.
- **Nombre en crates.io**: Verificar que `hl7-mllp` esté disponible antes del primer publish. No bloquea el desarrollo en workspace.
- **Shutdown graceful**: Diseñar `MllpServer` con un punto de extensión para señal de shutdown (e.g., `tokio::sync::watch::Receiver<bool>`). No implementar en Sesión 11, pero no diseñar de forma que lo imposibilite.
