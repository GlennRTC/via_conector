# Tasks: via-api — Sesión 4 (Pipelines CRUD)

**Spec:** `Via-SDD-MVP-v1.0.md` §9
**Crate path:** `crates/via-api/` (misma branch `feature/via-api`)
**Sesión de desarrollo:** Sesión 4 (SDD §16.2)
**Depende de:** Session 3 completa (JWT auth, AppState, router skeleton)

### Scope de esta sesión

Endpoints de pipelines del SDD §9:
- `GET  /api/v1/pipelines` — listar (cualquier rol)
- `POST /api/v1/pipelines` — crear (admin/operator)
- `GET  /api/v1/pipelines/:id` — obtener con canvas_state (cualquier rol)
- `PUT  /api/v1/pipelines/:id` — actualizar nombre, descripción, canvas_state (admin/operator)
- `DELETE /api/v1/pipelines/:id` — borrar, solo si status = draft o paused (admin)
- `POST /api/v1/pipelines/:id/activate` — status → active, stub sin executor (admin/operator)
- `POST /api/v1/pipelines/:id/pause` — status → paused (admin/operator)
- `POST /api/v1/pipelines/:id/validate` — stub que retorna 200 OK (admin/operator)

**No incluido en esta sesión:** connector_configs, pipeline_edges, executor, WebSocket.

### Decisiones de diseño

**canvas_state como JSONB opaco:** El PUT guarda el estado completo de ReactFlow como JSONB.
El executor lo leerá en sesiones futuras. Los campos de connector_configs y pipeline_edges se
poblarán cuando via-executor lo necesite.

**DELETE restringido:** Solo pipelines con status `draft` o `paused` se pueden borrar.
Si el pipeline está `active` o `error`, se retorna 409 Conflict.

**activate como stub:** Cambia status a `active`. El executor real se conectará en Sesión 7.
Loggear `tracing::warn!` indicando que no hay executor activo aún.

**via-db update general:** Agregar `queries::pipelines::update(id, name, description, canvas_state)`
que acepta `Option` para cada campo — solo actualiza los que no son `None`.

---

## Relevant Files

### Modified Files (via-db)
- `crates/via-db/src/queries/pipelines.rs` — agregar `update()`

### New Files (via-api)
- `crates/via-api/src/routes/pipelines.rs`

### Modified Files (via-api)
- `crates/via-api/src/routes/mod.rs` — montar rutas de pipelines

### Commands
- Build: `cargo build -p via-api`
- Test unit: `cargo test -p via-api`
- Test integración: `DATABASE_URL=... JWT_SECRET=... cargo test -p via-api -- --include-ignored`
- Lint: `cargo clippy -p via-api -- -D warnings`

---

## Tasks

- [ ] 1.0 via-db: update() general para pipelines
  - [ ] 1.1 Agregar `pub async fn update(pool, id, name, description, canvas_state) -> Result<Pipeline>` en
    `crates/via-db/src/queries/pipelines.rs`:
    - Parámetros: `name: Option<&str>`, `description: Option<Option<&str>>` (doble Option para limpiar el campo),
      `canvas_state: Option<serde_json::Value>`
    - SQL: `UPDATE pipelines SET name = COALESCE($2, name), description = COALESCE($3, description), canvas_state = COALESCE($4, canvas_state), updated_at = now() WHERE id = $1 RETURNING *`
    - Nota: para `description` usar `Option<Option<&str>>` no es ergonómico. Mejor enfoque: campos separados y SQL dinámico, o simplemente `update_fields(id, name, description, canvas_state)` donde todos son `Option`.
  - [ ] ✅ Verificación: `cargo build -p via-db`

- [ ] 2.0 Pipeline route handlers
  - [ ] 2.1 Crear `crates/via-api/src/routes/pipelines.rs` con los handlers:

    **Request/Response types:**
    ```rust
    #[derive(Deserialize)]
    pub struct CreatePipelineRequest {
        pub name: String,
        pub description: Option<String>,
    }

    #[derive(Deserialize)]
    pub struct UpdatePipelineRequest {
        pub name: Option<String>,
        pub description: Option<String>,
        pub canvas_state: Option<serde_json::Value>,
    }
    ```

    **Handlers:**
    - `list(auth: AuthUser, State(state)) -> Result<Json<Vec<Pipeline>>>`
    - `create(auth: AuthUser, State(state), Json(body)) -> Result<Json<Pipeline>>`
      - Verificar `auth.require_role(&["admin","operator"])`
    - `get(auth: AuthUser, State(state), Path(id)) -> Result<Json<Pipeline>>`
    - `update(auth: AuthUser, State(state), Path(id), Json(body)) -> Result<Json<Pipeline>>`
      - Verificar `auth.require_role(&["admin","operator"])`
    - `delete(auth: AuthUser, State(state), Path(id)) -> Result<StatusCode>`
      - Verificar `auth.require_role(&["admin"])`
      - Obtener pipeline, verificar status es `draft` o `paused` → sino 409
    - `activate(auth: AuthUser, State(state), Path(id)) -> Result<Json<Pipeline>>`
      - Verificar `auth.require_role(&["admin","operator"])`
      - `tracing::warn!("executor not active — pipeline set to active but will not run")`
    - `pause(auth: AuthUser, State(state), Path(id)) -> Result<Json<Pipeline>>`
      - Verificar `auth.require_role(&["admin","operator"])`
    - `validate(auth: AuthUser, State(state), Path(id)) -> Result<Json<Value>>`
      - Verificar `auth.require_role(&["admin","operator"])`
      - Stub: retornar `{ "valid": true, "warnings": [] }`
  - [ ] ✅ Verificación: `cargo build -p via-api`

- [ ] 3.0 Montar rutas en el router
  - [ ] 3.1 Actualizar `crates/via-api/src/routes/mod.rs`:
    ```rust
    pub mod pipelines;
    // Agregar al router:
    .route("/api/v1/pipelines",          get(pipelines::list).post(pipelines::create))
    .route("/api/v1/pipelines/:id",      get(pipelines::get).put(pipelines::update).delete(pipelines::delete))
    .route("/api/v1/pipelines/:id/activate",  post(pipelines::activate))
    .route("/api/v1/pipelines/:id/pause",     post(pipelines::pause))
    .route("/api/v1/pipelines/:id/validate",  post(pipelines::validate))
    ```
  - [ ] ✅ Verificación: `cargo build -p via-api`

- [ ] 4.0 Tests de integración
  - [ ] 4.1 Agregar tests `#[ignore]` en `pipelines.rs` `#[cfg(test)]`:
    - `create_list_get_pipeline`: POST create → GET list (aparece) → GET by id (campos correctos)
    - `update_pipeline`: crear → PUT update name + canvas_state → GET → verificar campos actualizados
    - `delete_requires_paused_or_draft`: crear → activate → DELETE → 409; luego pause → DELETE → 204
    - `activate_and_pause`: crear → activate (→ active) → pause (→ paused) → activate (→ active)
    - `validate_returns_ok`: crear → POST validate → 200 `{ valid: true }`
  - [ ] ✅ Verificación: `DATABASE_URL=... JWT_SECRET=... cargo test -p via-api -- --include-ignored`

- [ ] 5.0 Quality pass + smoke test + commit
  - [ ] 5.1 `cargo clippy -p via-api -- -D warnings`
  - [ ] 5.2 `cargo clippy -p via-db -- -D warnings`
  - [ ] 5.3 Smoke test manual:
    ```bash
    # Levantar API
    DATABASE_URL=postgresql://via:dev@host.docker.internal:5432/via \
      JWT_SECRET='changeme-at-least-32-chars-please!!' \
      cargo run -p via-api &

    # Login (crear admin primero si no existe)
    TOKEN=$(curl -s -X POST http://localhost:8080/api/v1/auth/login \
      -H "Content-Type: application/json" \
      -d '{"email":"admin@via.local","password":"Admin1234!"}' | python3 -c "import sys,json; print(json.load(sys.stdin)['access_token'])")

    # Crear pipeline
    curl -s -X POST http://localhost:8080/api/v1/pipelines \
      -H "Authorization: Bearer $TOKEN" \
      -H "Content-Type: application/json" \
      -d '{"name":"Test Pipeline","description":"smoke test"}' | python3 -m json.tool

    kill %1
    ```
  - [ ] 5.4 Verificación final: `cargo build --workspace`
  - [ ] 5.5 Commit:
    ```
    git commit -m "feat(via-api): Pipelines CRUD — list, create, get, update, delete, activate, pause"
    ```
