// Database repository layer
use sqlx::sqlite::SqlitePool;
use sqlx::migrate::MigrateDatabase;

/// Initialize the database connection pool and run migrations
pub async fn init_db(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    // Create database if it doesn't exist
    if !sqlx::Sqlite::database_exists(database_url).await.unwrap_or(false) {
        sqlx::Sqlite::create_database(database_url).await?;
    }

    // Create connection pool
    let pool = SqlitePool::connect(database_url).await?;

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;

    Ok(pool)
}

#[cfg(test)]
pub async fn init_test_db() -> SqlitePool {
    // Use in-memory database with migrations
    init_db("sqlite::memory:").await.expect("Failed to initialize test database")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_database_initialization() {
        let pool = init_test_db().await;
        
        // Verify brew_sessions table exists by querying it
        let result = sqlx::query("SELECT COUNT(*) as count FROM brew_sessions")
            .fetch_one(&pool)
            .await;
        
        assert!(result.is_ok(), "brew_sessions table should exist");
        
        pool.close().await;
    }

    #[tokio::test]
    async fn test_database_schema_constraints() {
        let pool = init_test_db().await;
        
        // Test water temperature constraint (should fail with temperature > 100)
        let result = sqlx::query(
            "INSERT INTO brew_sessions (id, brew_method, coffee_origin, grinder_used, grind_size, grind_range, water_temperature, brew_time, tasting_notes, created_at) 
             VALUES ('test-id', 'Pour Over', 'Ethiopia', 'Comandante', 'Medium', '15', 150.0, 180, 'Test notes', '2026-01-24T10:00:00Z')"
        )
        .execute(&pool)
        .await;
        
        assert!(result.is_err(), "Should fail with water temperature > 100");
        
        // Test valid insertion
        let result = sqlx::query(
            "INSERT INTO brew_sessions (id, brew_method, coffee_origin, grinder_used, grind_size, grind_range, water_temperature, brew_time, tasting_notes, created_at) 
             VALUES ('test-id-2', 'Pour Over', 'Ethiopia', 'Comandante', 'Medium', '15', 93.0, 180, 'Test notes', '2026-01-24T10:00:00Z')"
        )
        .execute(&pool)
        .await;
        
        assert!(result.is_ok(), "Should succeed with valid water temperature");
        
        pool.close().await;
    }

    #[tokio::test]
    async fn test_index_exists() {
        let pool = init_test_db().await;
        
        // Query to check if index exists
        let result: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name='idx_created_at'"
        )
        .fetch_one(&pool)
        .await
        .expect("Failed to query index");
        
        assert_eq!(result.0, 1, "idx_created_at index should exist");
        
        pool.close().await;
    }
}
