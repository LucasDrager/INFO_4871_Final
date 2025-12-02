/*
    This file defines the database connection and related functions for the auth service.
    It uses the sqlx crate for connection pooling and querying.

    The `connect` function creates a new connection pool to the PostgreSQL database using the provided URL.
    The `ping` function checks if the database connection is alive by executing a simple query.
*/

// sqlx is used for database connection pooling and queries
use sqlx::{postgres::PgPoolOptions, Pool, Postgres};

// Define a type alias for the database pool
pub type Db = Pool<Postgres>;

// Function to create and return a new database connection pool
pub async fn connect(database_url: &str) -> anyhow::Result<Db> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;
    Ok(pool)
}

// Function to ping the database to check connectivity
pub async fn ping(pool: &Db) -> bool {
    sqlx::query_scalar::<_, i32>("select 1")
        .fetch_one(pool)
        .await
        .is_ok()
}
