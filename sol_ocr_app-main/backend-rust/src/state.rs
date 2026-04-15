use crate::db::operations::DbPool;

pub struct AppState {
    pub db: DbPool,
}
