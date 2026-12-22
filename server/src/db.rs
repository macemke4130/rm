// Database connection pool, shared by all requests.
use sqlx::mysql::{MySqlPool, MySqlPoolOptions};

pub fn connect(url: &str) -> MySqlPool {
    MySqlPoolOptions::new()
        // JawsDB's free plan allows few connections, and the old server uses some too.
        .max_connections(3)
        // "Lazy" means: don't connect until the first query, so the server
        // still starts (and /health/db can report the problem) if the database is down.
        .connect_lazy(url)
        .expect("DATABASE_URL is not a valid MySQL URL")
}

// Applies any new files from server/migrations. sqlx records which ones have run
// in a `_sqlx_migrations` table, so each file only ever runs once.
pub async fn migrate(pool: &MySqlPool) {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .expect("database migration failed");
}
