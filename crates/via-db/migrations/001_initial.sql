-- migrations/001_initial.sql
-- Vía platform initial schema.
-- Reflects Option B principle: no product names in table or column names.

CREATE TABLE users (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email         TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('admin', 'operator', 'viewer')),
    created_at    TIMESTAMPTZ DEFAULT now()
);

CREATE TABLE pipelines (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name         TEXT NOT NULL,
    description  TEXT,
    status       TEXT NOT NULL DEFAULT 'draft'
                   CHECK (status IN ('draft', 'active', 'paused', 'error')),
    canvas_state JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_by   UUID REFERENCES users(id),
    created_at   TIMESTAMPTZ DEFAULT now(),
    updated_at   TIMESTAMPTZ DEFAULT now()
);

CREATE INDEX idx_pipelines_created_by ON pipelines (created_by);

CREATE TABLE connector_configs (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pipeline_id    UUID REFERENCES pipelines(id) ON DELETE CASCADE,
    node_id        TEXT NOT NULL,
    connector_type TEXT NOT NULL,
    config         JSONB NOT NULL,
    position_x     FLOAT,
    position_y     FLOAT,
    created_at     TIMESTAMPTZ DEFAULT now()
);

CREATE INDEX idx_connector_configs_pipeline_id ON connector_configs (pipeline_id);

CREATE TABLE connector_secrets (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    connector_id    UUID REFERENCES connector_configs(id) ON DELETE CASCADE,
    key_name        TEXT NOT NULL,
    encrypted_value TEXT NOT NULL,
    created_at      TIMESTAMPTZ DEFAULT now(),
    UNIQUE (connector_id, key_name)
);

CREATE TABLE pipeline_edges (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pipeline_id UUID REFERENCES pipelines(id) ON DELETE CASCADE,
    source_node TEXT NOT NULL,
    target_node TEXT NOT NULL,
    edge_id     TEXT NOT NULL
);

CREATE INDEX idx_pipeline_edges_pipeline_id ON pipeline_edges (pipeline_id);

-- Partitioned by range on logged_at for performance at scale.
-- PRIMARY KEY must include the partition key (PostgreSQL requirement).
CREATE TABLE message_logs (
    id               UUID NOT NULL DEFAULT gen_random_uuid(),
    pipeline_id      UUID NOT NULL,
    message_id       UUID NOT NULL,
    source_connector TEXT,
    dest_connector   TEXT,
    status           TEXT NOT NULL CHECK (status IN ('processing', 'success', 'failed', 'retrying')),
    error_details    TEXT,
    processing_ms    INTEGER,
    payload_hash     TEXT,
    logged_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (id, logged_at)
) PARTITION BY RANGE (logged_at);

CREATE TABLE message_logs_2026_05 PARTITION OF message_logs
    FOR VALUES FROM ('2026-05-01') TO ('2026-06-01');

CREATE TABLE message_logs_2026_06 PARTITION OF message_logs
    FOR VALUES FROM ('2026-06-01') TO ('2026-07-01');

CREATE INDEX idx_message_logs_pipeline_id ON message_logs (pipeline_id, logged_at);
CREATE INDEX idx_message_logs_message_id  ON message_logs (message_id);

CREATE TABLE error_queue (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pipeline_id UUID REFERENCES pipelines(id),
    message_id  UUID NOT NULL,
    error_type  TEXT NOT NULL,
    error_msg   TEXT,
    payload     JSONB,
    retry_count INTEGER DEFAULT 0,
    max_retries INTEGER DEFAULT 3,
    next_retry  TIMESTAMPTZ,
    created_at  TIMESTAMPTZ DEFAULT now()
);

CREATE INDEX idx_error_queue_pipeline_id ON error_queue (pipeline_id);
CREATE INDEX idx_error_queue_next_retry  ON error_queue (next_retry) WHERE next_retry IS NOT NULL;
