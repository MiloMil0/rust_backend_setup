mod routes;

use axum::{Router};
use sqlx::PgPool;

pub fn create_app(pool: PgPool) -> Router {
    routes::router(pool)  
}