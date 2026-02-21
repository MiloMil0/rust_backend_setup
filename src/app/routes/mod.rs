pub mod auth;
pub mod health;
pub mod ws;

use axum::Router;
use axum::routing::{get, post};
use sqlx::PgPool;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(auth::login), 
    components(schemas(auth::LoginRequest, auth::LoginResponse))
)]
struct ApiDoc;

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/auth/login", post(auth::login))
        .route("/ws", get(ws::ws_handler))
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(pool)
}