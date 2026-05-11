# Tasks: via-api — Sesión 3 (Axum skeleton + JWT auth)

**Spec:** `Via-SDD-MVP-v1.0.md` §9, §12.4, §13.1
**Crate path:** `crates/via-api/`
**Sesión de desarrollo:** Sesión 3 (SDD §16.2)
**Depende de:** `via-core`, `via-db`
**Sesión 4 (Pipelines CRUD) continúa en este mismo crate.**

### Scope de esta sesión
- Scaffold Axum + `GET /health`
- JWT auth: `POST /api/v1/auth/login`, `POST /api/v1/auth/refresh`
- Auth middleware: extractor `AuthUser` con Claims
- `POST /api/v1/setup/init` — crea el primer admin si la tabla `users` está vacía (setup wizard mínimo, SDD §12.4)
- via-db: migración 002 para `refresh_tokens`

### Decisiones de diseño

**Password hashing:** `argon2` (no bcrypt) — estándar moderno, recomendado por OWASP.

**Refresh tokens:** UUID aleatorio almacenado como hash SHA-256 en tabla `refresh_tokens`.
El token plano viaja en la respuesta; solo el hash se persiste. Expiración: 30 días.

**JWT Claims:**
```rust
struct Claims { sub: Uuid, role: String, exp: usize, iat: usize }
```
Access token: 8h. Firmado con `JWT_SECRET` (HS256).

**ApiError → HTTP:** `thiserror` enum que implementa `IntoResponse` de Axum.
Formato JSON: `{ "error": "...", "code": "..." }`.

**CORS:** `tower-http` CorsLayer — permite `localhost:5173` (React dev) y `localhost:80` (prod).

**Setup wizard mínimo:** `POST /api/v1/setup/init` sólo funciona si `users` está vacía.
Body: `{ email, password }`. Crea un admin y retorna JWT. Sin licencia ni TLS en esta sesión.

**Tracing:** `tracing-subscriber` con `EnvFilter` — nivel configurable por `RUST_LOG`.
Nunca loggear `password`, `password_hash`, ni `encrypted_value`.

**Tests de integración:** requieren `DATABASE_URL`. Marcados `#[ignore]`.
Correr con: `DATABASE_URL=... cargo test -p via-api -- --include-ignored`

---

## Relevant Files

### Modified Files (via-db)
- `crates/via-db/migrations/002_refresh_tokens.sql`
- `crates/via-db/src/models/refresh_token.rs`
- `crates/via-db/src/models/mod.rs`
- `crates/via-db/src/queries/refresh_tokens.rs`
- `crates/via-db/src/queries/mod.rs`
- `crates/via-db/src/lib.rs`

### New Files (via-api)
- `crates/via-api/Cargo.toml`
- `crates/via-api/src/main.rs`
- `crates/via-api/src/lib.rs`
- `crates/via-api/src/config.rs`
- `crates/via-api/src/error.rs`
- `crates/via-api/src/state.rs`
- `crates/via-api/src/auth/mod.rs`
- `crates/via-api/src/auth/jwt.rs`
- `crates/via-api/src/auth/password.rs`
- `crates/via-api/src/middleware/mod.rs`
- `crates/via-api/src/middleware/auth.rs`
- `crates/via-api/src/routes/mod.rs`
- `crates/via-api/src/routes/health.rs`
- `crates/via-api/src/routes/auth.rs`
- `crates/via-api/src/routes/setup.rs`

### Modified Files (workspace)
- `Cargo.toml` — descomentar `"crates/via-api"`

### Commands
- Build: `cargo build -p via-api`
- Run: `DATABASE_URL=... JWT_SECRET=... cargo run -p via-api`
- Test: `DATABASE_URL=... cargo test -p via-api -- --include-ignored`
- Lint: `cargo clippy -p via-api -- -D warnings`

---

## Instructions for Claude During Implementation

1. Trabajar una sub-tarea a la vez. Marcar `- [x]` al completar.
2. `via-api` puede importar `via-db` y `via-core`. No importar `hl7-mllp` ni connectors.
3. Nunca loggear passwords, hashes ni secrets.
4. Usar `?` para propagar errores — no `unwrap()` en código de producción.
5. Glenn corre los comandos en su terminal y pega los resultados.

---

## Tasks

- [ ] 0.0 Scaffold
  - [ ] 0.1 Branch: `git checkout -b feature/via-api`
  - [ ] 0.2 Crear `crates/via-api/Cargo.toml`:
    ```toml
    [package]
    name = "via-api"
    version = "0.1.0"
    edition = "2021"
    description = "Axum REST API + WebSocket for the Vía platform"

    [[bin]]
    name = "via-api"
    path = "src/main.rs"

    [dependencies]
    via-db   = { path = "../via-db" }
    via-core = { path = "../via-core" }
    axum            = { version = "0.7", features = ["macros"] }
    tokio           = { version = "1", features = ["full"] }
    tower           = "0.4"
    tower-http      = { version = "0.5", features = ["cors", "trace"] }
    jsonwebtoken    = "9"
    argon2          = "0.5"
    serde           = { version = "1", features = ["derive"] }
    serde_json      = "1"
    uuid            = { version = "1", features = ["v4", "serde"] }
    chrono          = { version = "0.4", features = ["serde"] }
    thiserror       = "1"
    tracing         = "0.1"
    tracing-subscriber = { version = "0.3", features = ["env-filter"] }

    [dev-dependencies]
    tower = { version = "0.4", features = ["util"] }
    ```
  - [ ] 0.3 Crear `crates/via-api/src/lib.rs` (solo `// via-api`)
  - [ ] 0.4 Crear `crates/via-api/src/main.rs` mínimo (solo `fn main() {}`)
  - [ ] 0.5 Descomentar `"crates/via-api"` en `Cargo.toml` raíz
  - [ ] ✅ Verificación: `cargo build -p via-api`

- [ ] 1.0 via-db: refresh_tokens
  - [ ] 1.1 Crear `crates/via-db/migrations/002_refresh_tokens.sql`:
    ```sql
    CREATE TABLE refresh_tokens (
        id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
        user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        token_hash  TEXT NOT NULL UNIQUE,
        expires_at  TIMESTAMPTZ NOT NULL,
        created_at  TIMESTAMPTZ DEFAULT now()
    );
    CREATE INDEX idx_refresh_tokens_user_id ON refresh_tokens (user_id);
    ```
  - [ ] 1.2 Crear `crates/via-db/src/models/refresh_token.rs`:
    - `pub struct RefreshToken { id, user_id, token_hash, expires_at, created_at }`
    - `#[derive(Debug, Clone, sqlx::FromRow)]`
  - [ ] 1.3 Re-exportar `RefreshToken` en `models/mod.rs` y `lib.rs`
  - [ ] 1.4 Crear `crates/via-db/src/queries/refresh_tokens.rs`:
    - `pub async fn create(pool, user_id, token_hash, expires_at) -> Result<RefreshToken>`
    - `pub async fn find_by_hash(pool, hash) -> Result<Option<RefreshToken>>`
    - `pub async fn delete(pool, id) -> Result<()>` — para logout / rotación
    - `pub async fn delete_expired(pool) -> Result<u64>` — limpieza periódica
  - [ ] 1.5 Agregar `pub mod refresh_tokens;` en `queries/mod.rs`
  - [ ] ✅ Verificación: `cargo build -p via-db`

- [ ] 2.0 AppConfig + AppState + ApiError
  - [ ] 2.1 Crear `crates/via-api/src/config.rs`:
    ```rust
    pub struct AppConfig {
        pub database_url: String,
        pub jwt_secret: String,       // mínimo 32 bytes
        pub jwt_expiry_secs: u64,     // default 28800 (8h)
        pub refresh_expiry_days: i64, // default 30
        pub host: String,             // default "0.0.0.0"
        pub port: u16,                // default 8080
    }
    impl AppConfig {
        pub fn from_env() -> Result<Self, String>  // lee DATABASE_URL, JWT_SECRET, PORT
    }
    ```
  - [ ] 2.2 Crear `crates/via-api/src/state.rs`:
    ```rust
    #[derive(Clone)]
    pub struct AppState {
        pub pool: via_db::DbPool,
        pub config: Arc<AppConfig>,
    }
    ```
  - [ ] 2.3 Crear `crates/via-api/src/error.rs` — `ApiError` que implementa `IntoResponse`:
    - Variantes: `Unauthorized`, `Forbidden`, `NotFound`, `Conflict(String)`, `BadRequest(String)`, `Internal(String)`
    - Respuesta JSON: `{ "error": "<mensaje>", "code": "<SNAKE_UPPER>" }`
    - HTTP status codes correctos por variante
  - [ ] 2.4 En `lib.rs`: declarar `pub mod config; pub mod error; pub mod state;`
  - [ ] ✅ Verificación: `cargo build -p via-api`

- [ ] 3.0 Auth utilities
  - [ ] 3.1 Crear `crates/via-api/src/auth/mod.rs`: `pub mod jwt; pub mod password;`
  - [ ] 3.2 Crear `crates/via-api/src/auth/jwt.rs`:
    ```rust
    #[derive(Debug, Serialize, Deserialize)]
    pub struct Claims {
        pub sub: Uuid,    // user ID
        pub role: String,
        pub exp: usize,
        pub iat: usize,
    }
    pub fn encode_token(user_id: Uuid, role: &str, secret: &str, expiry_secs: u64)
        -> Result<String, ApiError>
    pub fn decode_token(token: &str, secret: &str) -> Result<Claims, ApiError>
    ```
    - Unit tests en `#[cfg(test)]`:
      - `encode_decode_roundtrip`
      - `expired_token_returns_error`
  - [ ] 3.3 Crear `crates/via-api/src/auth/password.rs`:
    ```rust
    pub fn hash_password(password: &str) -> Result<String, ApiError>   // argon2
    pub fn verify_password(password: &str, hash: &str) -> Result<bool, ApiError>
    ```
    - Unit test: `hash_and_verify_roundtrip`
  - [ ] 3.4 En `lib.rs`: `pub mod auth;`
  - [ ] ✅ Verificación: `cargo build -p via-api` + `cargo test -p via-api` (unit tests)

- [ ] 4.0 Auth middleware
  - [ ] 4.1 Crear `crates/via-api/src/middleware/mod.rs`: `pub mod auth;`
  - [ ] 4.2 Crear `crates/via-api/src/middleware/auth.rs` — extractor `AuthUser`:
    ```rust
    #[derive(Debug, Clone)]
    pub struct AuthUser {
        pub user_id: Uuid,
        pub role: String,
    }
    // Implementa FromRequestParts<AppState>
    // Extrae "Authorization: Bearer <token>", valida JWT, retorna AuthUser o ApiError::Unauthorized
    ```
  - [ ] 4.3 En `lib.rs`: `pub mod middleware;`
  - [ ] ✅ Verificación: `cargo build -p via-api`

- [ ] 5.0 Routes skeleton + /health
  - [ ] 5.1 Crear `crates/via-api/src/routes/mod.rs` con `pub fn build_router(state: AppState) -> Router`
    - Montar: `/health`, `/api/v1/auth/...`, `/api/v1/setup/...`
    - CorsLayer: allow `http://localhost:5173`, `http://localhost`
    - TraceLayer de tower-http
  - [ ] 5.2 Crear `crates/via-api/src/routes/health.rs`:
    - `GET /health` → `{ "status": "ok", "version": env!("CARGO_PKG_VERSION") }` — sin auth
  - [ ] 5.3 En `lib.rs`: `pub mod routes;`
  - [ ] ✅ Verificación: `cargo build -p via-api`

- [ ] 6.0 Auth routes
  - [ ] 6.1 Crear `crates/via-api/src/routes/auth.rs`:
    - `POST /api/v1/auth/login`
      - Body: `{ email: String, password: String }`
      - Busca usuario en DB, verifica password con argon2
      - Genera access JWT + refresh token UUID
      - Hashea el UUID, persiste en `refresh_tokens` con `expires_at = now + 30d`
      - Response: `{ access_token, refresh_token, expires_in: 28800, user: { id, email, role } }`
      - Error 401 si email no existe o password incorrecta (mismo mensaje — no revelar cuál falló)
    - `POST /api/v1/auth/refresh`
      - Body: `{ refresh_token: String }`
      - Hashea el token recibido, busca en DB, verifica `expires_at`
      - Borra el token antiguo (rotación)
      - Genera nuevo access JWT + nuevo refresh token UUID, persiste
      - Response: misma estructura que login
      - Error 401 si token no existe o expiró
  - [ ] ✅ Verificación: `cargo build -p via-api`

- [ ] 7.0 Setup route
  - [ ] 7.1 Crear `crates/via-api/src/routes/setup.rs`:
    - `POST /api/v1/setup/init`
      - Verifica que `users` esté vacía (COUNT = 0); si no, retorna 409 Conflict
      - Body: `{ email: String, password: String }`
      - Crea usuario con role `admin`
      - Retorna JWT igual que login (el admin ya puede operar)
  - [ ] ✅ Verificación: `cargo build -p via-api`

- [ ] 8.0 main.rs
  - [ ] 8.1 Escribir `src/main.rs`:
    ```rust
    #[tokio::main]
    async fn main() {
        // 1. Init tracing (RUST_LOG env)
        // 2. AppConfig::from_env() — panic con mensaje claro si falta JWT_SECRET
        // 3. via_db::connect(&config.database_url).await
        // 4. build_router(AppState { pool, config })
        // 5. TcpListener::bind(host:port).await
        // 6. tracing::info!("listening on {addr}")
        // 7. axum::serve(listener, router).await
    }
    ```
  - [ ] ✅ Verificación: `cargo build -p via-api`

- [ ] 9.0 Tests + quality pass + commit
  - [ ] 9.1 Tests de integración en `routes/auth.rs` `#[cfg(test)]` marcados `#[ignore]`:
    - `setup_init_creates_admin`: POST /setup/init → 200, luego segundo POST → 409
    - `login_returns_jwt`: POST /setup/init, luego POST /auth/login con mismas creds → 200, access_token presente
    - `login_wrong_password_returns_401`
    - `refresh_rotates_token`: login → refresh con el refresh_token → nuevo access_token
  - [ ] 9.2 `cargo clippy -p via-api -- -D warnings`
  - [ ] 9.3 `cargo clippy -p via-db -- -D warnings` (por los cambios de esta sesión)
  - [ ] 9.4 `cargo doc -p via-api --no-deps`
  - [ ] 9.5 `cargo test -p via-api` (unit tests — sin DB)
  - [ ] 9.6 Con Docker: `DATABASE_URL=... JWT_SECRET=... cargo test -p via-api -- --include-ignored`
  - [ ] 9.7 Smoke test manual:
    ```bash
    DATABASE_URL=... JWT_SECRET=changeme cargo run -p via-api &
    curl http://localhost:8080/health
    curl -X POST http://localhost:8080/api/v1/setup/init \
      -H "Content-Type: application/json" \
      -d '{"email":"admin@via.local","password":"Admin1234!"}'
    ```
  - [ ] 9.8 Verificar independencia: `grep -r "hl7.mllp\|via-conn\|via-executor" crates/via-api/`
  - [ ] 9.9 Commit:
    ```
    git commit -m "feat(via-api): Axum skeleton, JWT auth, refresh tokens, /setup/init"
    ```
  - [ ] ✅ Verificación final: `cargo build --workspace`
