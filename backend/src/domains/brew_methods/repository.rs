// Repository layer for brew method database operations

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::models::{BrewMethod, CreateBrewMethodRequest};

/// Creates a new brew method in the database
/// Returns the created BrewMethod with generated ID and timestamp
pub async fn create_brew_method(
    pool: &SqlitePool,
    request: CreateBrewMethodRequest,
) -> Result<BrewMethod, sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    let created_at = Utc::now();

    sqlx::query(
        "INSERT INTO brew_methods (id, name, description, brewer_id, created_at) 
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&request.name)
    .bind(&request.description)
    .bind(&request.brewer_id)
    .bind(created_at.to_rfc3339())
    .execute(pool)
    .await?;

    Ok(BrewMethod {
        id,
        name: request.name,
        description: request.description,
        brewer_id: request.brewer_id,
        created_at,
    })
}

/// Retrieves all brew methods, sorted by created_at descending
pub async fn get_brew_methods(pool: &SqlitePool) -> Result<Vec<BrewMethod>, sqlx::Error> {
    let brew_methods = sqlx::query_as::<_, BrewMethod>(
        "SELECT id, name, description, brewer_id, created_at 
         FROM brew_methods 
         ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;

    Ok(brew_methods)
}

/// Retrieves a specific brew method by ID
/// Returns None if the brew method is not found
pub async fn get_brew_method_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<BrewMethod>, sqlx::Error> {
    let brew_method = sqlx::query_as::<_, BrewMethod>(
        "SELECT id, name, description, brewer_id, created_at 
         FROM brew_methods 
         WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(brew_method)
}

/// Deletes a brew method by ID
/// Returns the number of affected rows (0 if not found, 1 if deleted)
pub async fn delete_brew_method(pool: &SqlitePool, id: &str) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM brew_methods WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::init_test_db;

    async fn setup_test_db() -> SqlitePool {
        let pool = init_test_db().await;
        sqlx::query("DELETE FROM brew_methods")
            .execute(&pool)
            .await
            .expect("Failed to clear brew_methods table for test isolation");
        pool
    }

    fn create_test_request() -> CreateBrewMethodRequest {
        CreateBrewMethodRequest {
            name: "V60".to_string(),
            description: Some("Pour-over method using Hario V60 dripper".to_string()),
            brewer_id: None,
        }
    }

    #[tokio::test]
    async fn test_create_brew_method_success() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let result = create_brew_method(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew method");

        let brew_method = result.unwrap();
        assert!(!brew_method.id.is_empty(), "ID should be generated");
        assert_eq!(brew_method.name, request.name);
        assert_eq!(brew_method.description, request.description);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_method_without_description() {
        let pool = setup_test_db().await;
        let request = CreateBrewMethodRequest {
            name: "Aeropress".to_string(),
            description: None,
            brewer_id: None,
        };

        let result = create_brew_method(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew method without description");

        let brew_method = result.unwrap();
        assert_eq!(brew_method.name, request.name);
        assert_eq!(brew_method.description, None);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_method_generates_unique_ids() {
        let pool = setup_test_db().await;
        let request = create_test_request();
        let mut second_request = create_test_request();
        second_request.name = "V60 Second".to_string();

        let method1 = create_brew_method(&pool, request.clone()).await.unwrap();
        let method2 = create_brew_method(&pool, second_request).await.unwrap();

        assert_ne!(method1.id, method2.id, "IDs should be unique");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_method_by_id_found() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let created = create_brew_method(&pool, request).await.unwrap();
        let result = get_brew_method_by_id(&pool, &created.id).await;

        assert!(result.is_ok(), "Failed to retrieve brew method");
        let brew_method = result.unwrap();
        assert!(brew_method.is_some(), "Brew method should be found");

        let brew_method = brew_method.unwrap();
        assert_eq!(brew_method.id, created.id);
        assert_eq!(brew_method.name, created.name);
        assert_eq!(brew_method.description, created.description);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_method_by_id_not_found() {
        let pool = setup_test_db().await;

        let result = get_brew_method_by_id(&pool, "non-existent-id").await;
        assert!(result.is_ok(), "Query should succeed");
        assert!(result.unwrap().is_none(), "Should return None for non-existent ID");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_methods_empty_database() {
        let pool = setup_test_db().await;

        let result = get_brew_methods(&pool).await;
        assert!(result.is_ok(), "Failed to retrieve brew methods");

        let brew_methods = result.unwrap();
        assert_eq!(brew_methods.len(), 0, "Should return empty list");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_methods_sorted_by_created_at_desc() {
        let pool = setup_test_db().await;

        // Create brew methods with slight delays to ensure different timestamps
        let mut request1 = create_test_request();
        request1.name = "First".to_string();
        let method1 = create_brew_method(&pool, request1).await.unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

        let mut request2 = create_test_request();
        request2.name = "Second".to_string();
        let method2 = create_brew_method(&pool, request2).await.unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

        let mut request3 = create_test_request();
        request3.name = "Third".to_string();
        let method3 = create_brew_method(&pool, request3).await.unwrap();

        // Retrieve brew methods
        let result = get_brew_methods(&pool).await;
        assert!(result.is_ok(), "Failed to retrieve brew methods");
        let brew_methods = result.unwrap();

        assert_eq!(brew_methods.len(), 3, "Should have 3 brew methods");
        // Most recent first
        assert_eq!(brew_methods[0].id, method3.id, "Third method should be first");
        assert_eq!(brew_methods[1].id, method2.id, "Second method should be second");
        assert_eq!(brew_methods[2].id, method1.id, "First method should be last");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_delete_brew_method_success() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let created = create_brew_method(&pool, request).await.unwrap();
        let result = delete_brew_method(&pool, &created.id).await;

        assert!(result.is_ok(), "Failed to delete brew method");
        assert_eq!(result.unwrap(), 1, "Should delete exactly 1 row");

        // Verify it's deleted
        let get_result = get_brew_method_by_id(&pool, &created.id).await.unwrap();
        assert!(get_result.is_none(), "Brew method should be deleted");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_delete_brew_method_not_found() {
        let pool = setup_test_db().await;

        let result = delete_brew_method(&pool, "non-existent-id").await;
        assert!(result.is_ok(), "Delete should succeed even if not found");
        assert_eq!(result.unwrap(), 0, "Should delete 0 rows");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_brew_method_crud_cycle() {
        let pool = setup_test_db().await;

        // CREATE
        let request = create_test_request();
        let created = create_brew_method(&pool, request.clone()).await.unwrap();
        assert_eq!(created.name, request.name);

        // READ by ID
        let retrieved = get_brew_method_by_id(&pool, &created.id).await.unwrap();
        assert!(retrieved.is_some());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.id, created.id);
        assert_eq!(retrieved.name, created.name);

        // READ in list
        let brew_methods = get_brew_methods(&pool).await.unwrap();
        assert_eq!(brew_methods.len(), 1);
        assert_eq!(brew_methods[0].id, created.id);

        // DELETE
        let delete_result = delete_brew_method(&pool, &created.id).await.unwrap();
        assert_eq!(delete_result, 1);

        // Verify deletion
        let get_result = get_brew_method_by_id(&pool, &created.id).await.unwrap();
        assert!(get_result.is_none());

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_method_with_long_description() {
        let pool = setup_test_db().await;

        let request = CreateBrewMethodRequest {
            name: "Complex Method".to_string(),
            description: Some("This is a very detailed description of a complex brewing method that involves multiple steps and precise timing to achieve the perfect extraction".to_string()),
            brewer_id: None,
        };

        let result = create_brew_method(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew method with long description");

        let brew_method = result.unwrap();
        assert_eq!(brew_method.description, request.description);

        pool.close().await;
    }
}
