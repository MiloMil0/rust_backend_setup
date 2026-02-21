mod app; 
mod db;   

use app::create_app;
use db::connect;
use sqlx::PgPool;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let database_url: String = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool: PgPool = connect(&database_url).await;
    let app: axum::Router = create_app(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("Listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}