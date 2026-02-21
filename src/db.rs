use sqlx::{PgPool, migrate::Migrator};

pub static MIGRATOR: Migrator = sqlx::migrate!();

pub async fn connect(database_url: &str) -> PgPool {
    let pool = PgPool::connect(database_url).await
        .expect("Failed to connect to DB");
    MIGRATOR.run(&pool).await.expect("Migrations failed");
    pool
}


