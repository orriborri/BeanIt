// Business logic for brew method operations

use sqlx::SqlitePool;

use crate::models::{BrewMethod, CreateBrewMethodRequest, BrewMethodListResponse, ErrorResponse};
use super::repository as brew_method_repository;

/// Service error type for business logic errors
#[derive(Debug, thiserror::Error)]
pub enum BrewMethodServiceError {
    #[error("Validation failed: {0}")]
    ValidationError(String),
    #[error("Brew method not found with id: {0}")]
    NotFound(String),
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
}

impl BrewMethodServiceError {
    /// Converts service error to HTTP error response
    pub fn to_error_response(&self) -> ErrorResponse {
        match self {
            BrewMethodServiceError::ValidationError(msg) => {
                ErrorResponse::new(format!("Validation failed: {}", msg))
            }
            BrewMethodServiceError::NotFound(id) => {
                ErrorResponse::new(format!("Brew method not found with id: {}", id))
            }
            BrewMethodServiceError::DatabaseError(err) => {
                ErrorResponse::new(format!("Database error: {}", err))
            }
        }
    }
}

/// Creates a new brew method with validation
/// Validates the request data before saving to database
pub async fn create_brew_method(
    pool: &SqlitePool,
    request: CreateBrewMethodRequest,
) -> Result<BrewMethod, BrewMethodServiceError> {
    // Validate the request data
    if let Err(validation_errors) = request.validate() {
        let error_msg = validation_errors.join(", ");
        return Err(BrewMethodServiceError::ValidationError(error_msg));
    }

    // Create the brew method via repository
    let brew_method = brew_method_repository::create_brew_method(pool, request).await?;

    Ok(brew_method)
}

/// Retrieves all brew methods
pub async fn get_brew_methods(pool: &SqlitePool) -> Result<BrewMethodListResponse, BrewMethodServiceError> {
    // Retrieve brew methods from repository
    let brew_methods = brew_method_repository::get_brew_methods(pool).await?;

    Ok(BrewMethodListResponse { brew_methods })
}

/// Retrieves a specific brew method by ID
/// Returns NotFound error if the brew method doesn't exist
pub async fn get_brew_method_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<BrewMethod, BrewMethodServiceError> {
    // Validate ID is not empty
    if id.trim().is_empty() {
        return Err(BrewMethodServiceError::ValidationError(
            "brew method id cannot be empty".to_string(),
        ));
    }

    // Retrieve brew method from repository
    let brew_method = brew_method_repository::get_brew_method_by_id(pool, id).await?;

    match brew_method {
        Some(brew_method) => Ok(brew_method),
        None => Err(BrewMethodServiceError::NotFound(id.to_string())),
    }
}

/// Deletes a brew method by ID
/// Returns NotFound error if the brew method doesn't exist
pub async fn delete_brew_method(pool: &SqlitePool, id: &str) -> Result<(), BrewMethodServiceError> {
    // Validate ID is not empty
    if id.trim().is_empty() {
        return Err(BrewMethodServiceError::ValidationError(
            "brew method id cannot be empty".to_string(),
        ));
    }

    // Delete brew method via repository
    let rows_affected = brew_method_repository::delete_brew_method(pool, id).await?;

    if rows_affected == 0 {
        return Err(BrewMethodServiceError::NotFound(id.to_string()));
    }

    Ok(())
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

    fn create_valid_request() -> CreateBrewMethodRequest {
        CreateBrewMethodRequest {
            name: "V60".to_string(),
            description: Some("Pour-over method using Hario V60 dripper".to_string()),
            brewer_id: None,
        }
    }

    #[tokio::test]
    async fn test_create_brew_method_success() {
        let pool = setup_test_db().await;
        let request = create_valid_request();

        let result = create_brew_method(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew method");

        let brew_method = result.unwrap();
        assert!(!brew_method.id.is_empty(), "ID should be generated");
        assert_eq!(brew_method.name, request.name);
        assert_eq!(brew_method.description, request.description);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_method_validation_error() {
        let pool = setup_test_db().await;
        let mut request = create_valid_request();
        request.name = "".to_string(); // Empty name

        let result = create_brew_method(&pool, request).await;
        assert!(result.is_err(), "Should fail validation");

        match result.unwrap_err() {
            BrewMethodServiceError::ValidationError(msg) => {
                assert!(msg.contains("name is required"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_method_name_too_long() {
        let pool = setup_test_db().await;
        let request = CreateBrewMethodRequest {
            brewer_id: None,
            name: "a".repeat(101), // 101 characters
            description: None,
        };

        let result = create_brew_method(&pool, request).await;
        assert!(result.is_err(), "Should fail validation");

        match result.unwrap_err() {
            BrewMethodServiceError::ValidationError(msg) => {
                assert!(msg.contains("name must be 100 characters or less"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_methods_empty_database() {
        let pool = setup_test_db().await;

        let result = get_brew_methods(&pool).await;
        assert!(result.is_ok(), "Failed to get brew methods");

        let response = result.unwrap();
        assert_eq!(response.brew_methods.len(), 0, "Should return empty list");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_methods_with_data() {
        let pool = setup_test_db().await;

        // Create a few brew methods
        for i in 0..3 {
            let mut request = create_valid_request();
            request.name = format!("Method {}", i);
            create_brew_method(&pool, request).await.unwrap();
        }

        let result = get_brew_methods(&pool).await;
        assert!(result.is_ok(), "Failed to get brew methods");

        let response = result.unwrap();
        assert_eq!(response.brew_methods.len(), 3, "Should return all 3 methods");

        // Verify they're sorted by created_at DESC (most recent first)
        for i in 0..2 {
            assert!(response.brew_methods[i].created_at >= response.brew_methods[i + 1].created_at);
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_method_by_id_success() {
        let pool = setup_test_db().await;

        // Create a brew method
        let request = create_valid_request();
        let created = create_brew_method(&pool, request).await.unwrap();

        // Retrieve it by ID
        let result = get_brew_method_by_id(&pool, &created.id).await;
        assert!(result.is_ok(), "Failed to get brew method by ID");

        let brew_method = result.unwrap();
        assert_eq!(brew_method.id, created.id);
        assert_eq!(brew_method.name, created.name);
        assert_eq!(brew_method.description, created.description);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_method_by_id_not_found() {
        let pool = setup_test_db().await;

        let result = get_brew_method_by_id(&pool, "non-existent-id").await;
        assert!(result.is_err(), "Should fail with not found");

        match result.unwrap_err() {
            BrewMethodServiceError::NotFound(id) => {
                assert_eq!(id, "non-existent-id");
            }
            _ => panic!("Expected NotFound error"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_method_by_id_empty_id() {
        let pool = setup_test_db().await;

        let result = get_brew_method_by_id(&pool, "").await;
        assert!(result.is_err(), "Should fail with empty ID");

        match result.unwrap_err() {
            BrewMethodServiceError::ValidationError(msg) => {
                assert!(msg.contains("id cannot be empty"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_delete_brew_method_success() {
        let pool = setup_test_db().await;

        // Create a brew method
        let request = create_valid_request();
        let created = create_brew_method(&pool, request).await.unwrap();

        // Delete it
        let result = delete_brew_method(&pool, &created.id).await;
        assert!(result.is_ok(), "Failed to delete brew method");

        // Verify it's deleted
        let get_result = get_brew_method_by_id(&pool, &created.id).await;
        assert!(get_result.is_err(), "Brew method should be deleted");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_delete_brew_method_not_found() {
        let pool = setup_test_db().await;

        let result = delete_brew_method(&pool, "non-existent-id").await;
        assert!(result.is_err(), "Should fail with not found");

        match result.unwrap_err() {
            BrewMethodServiceError::NotFound(id) => {
                assert_eq!(id, "non-existent-id");
            }
            _ => panic!("Expected NotFound error"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_brew_method_service_error_to_error_response() {
        // Test ValidationError
        let validation_err = BrewMethodServiceError::ValidationError("test validation".to_string());
        let response = validation_err.to_error_response();
        assert!(response.error.contains("Validation failed"));
        assert!(response.error.contains("test validation"));

        // Test NotFound
        let not_found_err = BrewMethodServiceError::NotFound("test-id".to_string());
        let response = not_found_err.to_error_response();
        assert!(response.error.contains("not found"));
        assert!(response.error.contains("test-id"));
    }

    #[tokio::test]
    async fn test_service_layer_business_logic_integration() {
        let pool = setup_test_db().await;

        // Test complete workflow: create -> list -> get by id -> delete
        
        // CREATE multiple brew methods
        let mut created_ids = Vec::new();
        for i in 0..3 {
            let mut request = create_valid_request();
            request.name = format!("Method {}", i);
            request.description = Some(format!("Description for method {}", i));
            
            let brew_method = create_brew_method(&pool, request).await.unwrap();
            created_ids.push(brew_method.id.clone());
        }

        // LIST brew methods
        let list_response = get_brew_methods(&pool).await.unwrap();
        assert_eq!(list_response.brew_methods.len(), 3);
        
        // Verify they're sorted by created_at DESC (most recent first)
        for i in 0..2 {
            assert!(list_response.brew_methods[i].created_at >= list_response.brew_methods[i + 1].created_at);
        }

        // GET each brew method by ID
        for id in &created_ids {
            let brew_method = get_brew_method_by_id(&pool, id).await.unwrap();
            assert_eq!(brew_method.id, *id);
            assert!(brew_method.name.starts_with("Method"));
            assert!(brew_method.description.is_some());
        }

        // DELETE each brew method
        for id in &created_ids {
            let result = delete_brew_method(&pool, id).await;
            assert!(result.is_ok(), "Failed to delete brew method {}", id);
        }

        // Verify all are deleted
        let final_list = get_brew_methods(&pool).await.unwrap();
        assert_eq!(final_list.brew_methods.len(), 0);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_method_without_description() {
        let pool = setup_test_db().await;

        let request = CreateBrewMethodRequest {
            brewer_id: None,
            name: "Simple Method".to_string(),
            description: None,
        };

        let result = create_brew_method(&pool, request.clone()).await;
        assert!(result.is_ok(), "Should accept method without description");

        let brew_method = result.unwrap();
        assert_eq!(brew_method.name, request.name);
        assert_eq!(brew_method.description, None);

        pool.close().await;
    }
}
