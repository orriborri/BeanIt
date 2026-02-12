// Repository layer for grinder database operations

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::models::{Grinder, CreateGrinderRequest};

/// Creates a new grinder in the database
/// Returns the created Grinder with generated ID and timestamp
pub async fn create_grinder(
    pool: &SqlitePool,
    request: CreateGrinderRequest,
) -> Result<Grinder, sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    let created_at = Utc::now();

    sqlx::query(
        "INSERT INTO grinders (id, name, brand, grinder_type, scale_type, scale_min, scale_max, created_at) 
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&request.name)
    .bind(&request.brand)
    .bind(&request.grinder_type)
    .bind(&request.scale_type)
    .bind(&request.scale_min)
    .bind(&request.scale_max)
    .bind(created_at.to_rfc3339())
    .execute(pool)
    .await?;

    Ok(Grinder {
        id,
        name: request.name,
        brand: request.brand,
        grinder_type: request.grinder_type,
        scale_type: request.scale_type,
        scale_min: request.scale_min,
        scale_max: request.scale_max,
        created_at,
    })
}

/// Retrieves all grinders, sorted by created_at descending
pub async fn get_grinders(pool: &SqlitePool) -> Result<Vec<Grinder>, sqlx::Error> {
    let grinders = sqlx::query_as::<_, Grinder>(
        "SELECT id, name, brand, grinder_type, scale_type, scale_min, scale_max, created_at 
         FROM grinders 
         ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;

    Ok(grinders)
}

/// Retrieves a specific grinder by ID
/// Returns None if the grinder is not found
pub async fn get_grinder_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<Grinder>, sqlx::Error> {
    let grinder = sqlx::query_as::<_, Grinder>(
        "SELECT id, name, brand, grinder_type, scale_type, scale_min, scale_max, created_at 
         FROM grinders 
         WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(grinder)
}

/// Deletes a grinder by ID
/// Returns the number of affected rows (0 if not found, 1 if deleted)
pub async fn delete_grinder(pool: &SqlitePool, id: &str) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM grinders WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::{init_db, init_test_db};

    async fn setup_test_db() -> SqlitePool {
        let pool = init_test_db().await;
        pool
    }

    fn create_test_request() -> CreateGrinderRequest {
        CreateGrinderRequest {
            name: "C40 MK4".to_string(),
            brand: "Comandante".to_string(),
            grinder_type: "Manual".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        }
    }

    #[tokio::test]
    async fn test_create_grinder_success() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let result = create_grinder(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create grinder");

        let grinder = result.unwrap();
        assert!(!grinder.id.is_empty(), "ID should be generated");
        assert_eq!(grinder.name, request.name);
        assert_eq!(grinder.brand, request.brand);
        assert_eq!(grinder.grinder_type, request.grinder_type);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_grinder_generates_unique_ids() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let grinder1 = create_grinder(&pool, request.clone()).await.unwrap();
        let grinder2 = create_grinder(&pool, request.clone()).await.unwrap();

        assert_ne!(grinder1.id, grinder2.id, "IDs should be unique");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_grinder_by_id_found() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let created = create_grinder(&pool, request).await.unwrap();
        let result = get_grinder_by_id(&pool, &created.id).await;

        assert!(result.is_ok(), "Failed to retrieve grinder");
        let grinder = result.unwrap();
        assert!(grinder.is_some(), "Grinder should be found");

        let grinder = grinder.unwrap();
        assert_eq!(grinder.id, created.id);
        assert_eq!(grinder.name, created.name);
        assert_eq!(grinder.brand, created.brand);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_grinder_by_id_not_found() {
        let pool = setup_test_db().await;

        let result = get_grinder_by_id(&pool, "non-existent-id").await;
        assert!(result.is_ok(), "Query should succeed");
        assert!(result.unwrap().is_none(), "Should return None for non-existent ID");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_grinders_empty_database() {
        let pool = setup_test_db().await;

        let result = get_grinders(&pool).await;
        assert!(result.is_ok(), "Failed to retrieve grinders");

        let grinders = result.unwrap();
        assert_eq!(grinders.len(), 0, "Should return empty list");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_grinders_sorted_by_created_at_desc() {
        let pool = setup_test_db().await;

        // Create grinders with slight delays to ensure different timestamps
        let mut request1 = create_test_request();
        request1.name = "First".to_string();
        let grinder1 = create_grinder(&pool, request1).await.unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

        let mut request2 = create_test_request();
        request2.name = "Second".to_string();
        let grinder2 = create_grinder(&pool, request2).await.unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

        let mut request3 = create_test_request();
        request3.name = "Third".to_string();
        let grinder3 = create_grinder(&pool, request3).await.unwrap();

        // Retrieve grinders
        let result = get_grinders(&pool).await;
        assert!(result.is_ok(), "Failed to retrieve grinders");
        let grinders = result.unwrap();

        assert_eq!(grinders.len(), 3, "Should have 3 grinders");
        // Most recent first
        assert_eq!(grinders[0].id, grinder3.id, "Third grinder should be first");
        assert_eq!(grinders[1].id, grinder2.id, "Second grinder should be second");
        assert_eq!(grinders[2].id, grinder1.id, "First grinder should be last");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_delete_grinder_success() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let created = create_grinder(&pool, request).await.unwrap();
        let result = delete_grinder(&pool, &created.id).await;

        assert!(result.is_ok(), "Failed to delete grinder");
        assert_eq!(result.unwrap(), 1, "Should delete exactly 1 row");

        // Verify it's deleted
        let get_result = get_grinder_by_id(&pool, &created.id).await.unwrap();
        assert!(get_result.is_none(), "Grinder should be deleted");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_delete_grinder_not_found() {
        let pool = setup_test_db().await;

        let result = delete_grinder(&pool, "non-existent-id").await;
        assert!(result.is_ok(), "Delete should succeed even if not found");
        assert_eq!(result.unwrap(), 0, "Should delete 0 rows");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_grinder_crud_cycle() {
        let pool = setup_test_db().await;

        // CREATE
        let request = create_test_request();
        let created = create_grinder(&pool, request.clone()).await.unwrap();
        assert_eq!(created.name, request.name);

        // READ by ID
        let retrieved = get_grinder_by_id(&pool, &created.id).await.unwrap();
        assert!(retrieved.is_some());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.id, created.id);
        assert_eq!(retrieved.name, created.name);

        // READ in list
        let grinders = get_grinders(&pool).await.unwrap();
        assert_eq!(grinders.len(), 1);
        assert_eq!(grinders[0].id, created.id);

        // DELETE
        let delete_result = delete_grinder(&pool, &created.id).await.unwrap();
        assert_eq!(delete_result, 1);

        // Verify deletion
        let get_result = get_grinder_by_id(&pool, &created.id).await.unwrap();
        assert!(get_result.is_none());

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_grinder_with_electric_type() {
        let pool = setup_test_db().await;

        let request = CreateGrinderRequest {
            name: "Encore".to_string(),
            brand: "Baratza".to_string(),
            grinder_type: "Electric".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };

        let result = create_grinder(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create electric grinder");

        let grinder = result.unwrap();
        assert_eq!(grinder.grinder_type, "Electric");

        pool.close().await;
    }
}