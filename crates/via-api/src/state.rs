use crate::config::AppConfig;
use std::sync::Arc;
use via_db::DbPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
    pub config: Arc<AppConfig>,
}
