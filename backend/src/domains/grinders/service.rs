// Business logic for grinder operations

use sqlx::SqlitePool;

use crate::models::{Grinder, CreateGrinderRequest, GrinderListResponse, ErrorResponse};
use super::repository as grinder_repository;

/// Service error type for business logic errors
#[derive(Debug, thiserror::Error)]
pub enum GrinderServiceError {
    #[error("Validation failed: {0}")]
    ValidationError(String),
    #[error("Grinder not found with id: {0}")]
    NotFound(String),
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
}

impl GrinderServiceError {
    /// Converts service error to HTTP error response
    pub fn to_error_response(&self) -> ErrorResponse {
        match self {
            GrinderServiceError::ValidationError(msg) => {
                ErrorResponse::new(format!("Validation failed: {}", msg))
            }
            GrinderServiceError::NotFound(id) => {
                ErrorResponse::new(format!("Grinder not found with id: {}", id))
            }
            GrinderServiceError::DatabaseError(err) => {
                ErrorResponse::new(format!("Database error: {}", err))
            }
        }
    }
}

/// Creates a new grinder with validation
/// Validates the request data before saving to database
pub async fn create_grinder(
    pool: &SqlitePool,
    request: CreateGrinderRequest,
) -> Result<Grinder, GrinderServiceError> {
    // Validate the request data
    if let Err(validation_errors) = request.validate() {
        let error_msg = validation_errors.join(", ");
        return Err(GrinderServiceError::ValidationError(error_msg));
    }

    // Create the grinder via repository
    let grinder = grinder_repository::create_grinder(pool, request).await?;

    Ok(grinder)
}

/// Retrieves all grinders
pub async fn get_grinders(pool: &SqlitePool) -> Result<GrinderListResponse, GrinderServiceError> {
    // Retrieve grinders from repository
    let grinders = grinder_repository::get_grinders(pool).await?;

    Ok(GrinderListResponse { grinders })
}

/// Retrieves a specific grinder by ID
/// Returns NotFound error if the grinder doesn't exist
pub async fn get_grinder_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Grinder, GrinderServiceError> {
    // Validate ID is not empty
    if id.trim().is_empty() {
        return Err(GrinderServiceError::ValidationError(
            "grinder id cannot be empty".to_string(),
        ));
    }

    // Retrieve grinder from repository
    let grinder = grinder_repository::get_grinder_by_id(pool, id).await?;

    match grinder {
        Some(grinder) => Ok(grinder),
        None => Err(GrinderServiceError::NotFound(id.to_string())),
    }
}

/// Deletes a grinder by ID
/// Returns NotFound error if the grinder doesn't exist
pub async fn delete_grinder(pool: &SqlitePool, id: &str) -> Result<(), GrinderServiceError> {
    // Validate ID is not empty
    if id.trim().is_empty() {
        return Err(GrinderServiceError::ValidationError(
            "grinder id cannot be empty".to_string(),
        ));
    }

    // Delete grinder via repository
    let rows_affected = grinder_repository::delete_grinder(pool, id).await?;

    if rows_affected == 0 {
        return Err(GrinderServiceError::NotFound(id.to_string()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::{init_db, init_test_db};

    async fn setup_test_db() -> SqlitePool {
        let pool = init_test_db().await;
        pool
    }

    fn create_valid_request() -> CreateGrinderRequest {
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
        let request = create_valid_request();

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
    async fn test_create_grinder_validation_error() {
        let pool = setup_test_db().await;
        let mut request = create_valid_request();
        request.grinder_type = "Invalid".to_string(); // Invalid type

        let result = create_grinder(&pool, request).await;
        assert!(result.is_err(), "Should fail validation");

        match result.unwrap_err() {
            GrinderServiceError::ValidationError(msg) => {
                assert!(msg.contains("grinder_type"));
                assert!(msg.contains("Invalid"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_grinder_multiple_validation_errors() {
        let pool = setup_test_db().await;
        let request = CreateGrinderRequest {
            name: "".to_string(), // Empty
            brand: "".to_string(), // Empty
            grinder_type: "Invalid".to_string(), // Invalid
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };

        let result = create_grinder(&pool, request).await;
        assert!(result.is_err(), "Should fail validation");

        match result.unwrap_err() {
            GrinderServiceError::ValidationError(msg) => {
                assert!(msg.contains("name"));
                assert!(msg.contains("brand"));
                assert!(msg.contains("grinder_type"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_grinders_empty_database() {
        let pool = setup_test_db().await;

        let result = get_grinders(&pool).await;
        assert!(result.is_ok(), "Failed to get grinders");

        let response = result.unwrap();
        assert_eq!(response.grinders.len(), 0, "Should return empty list");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_grinders_with_data() {
        let pool = setup_test_db().await;

        // Create a few grinders
        for i in 0..3 {
            let mut request = create_valid_request();
            request.name = format!("Grinder {}", i);
            create_grinder(&pool, request).await.unwrap();
        }

        let result = get_grinders(&pool).await;
        assert!(result.is_ok(), "Failed to get grinders");

        let response = result.unwrap();
        assert_eq!(response.grinders.len(), 3, "Should return all 3 grinders");

        // Verify they're sorted by created_at DESC (most recent first)
        for i in 0..2 {
            assert!(response.grinders[i].created_at >= response.grinders[i + 1].created_at);
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_grinder_by_id_success() {
        let pool = setup_test_db().await;

        // Create a grinder
        let request = create_valid_request();
        let created = create_grinder(&pool, request).await.unwrap();

        // Retrieve it by ID
        let result = get_grinder_by_id(&pool, &created.id).await;
        assert!(result.is_ok(), "Failed to get grinder by ID");

        let grinder = result.unwrap();
        assert_eq!(grinder.id, created.id);
        assert_eq!(grinder.name, created.name);
        assert_eq!(grinder.brand, created.brand);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_grinder_by_id_not_found() {
        let pool = setup_test_db().await;

        let result = get_grinder_by_id(&pool, "non-existent-id").await;
        assert!(result.is_err(), "Should fail with not found");

        match result.unwrap_err() {
            GrinderServiceError::NotFound(id) => {
                assert_eq!(id, "non-existent-id");
            }
            _ => panic!("Expected NotFound error"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_grinder_by_id_empty_id() {
        let pool = setup_test_db().await;

        let result = get_grinder_by_id(&pool, "").await;
        assert!(result.is_err(), "Should fail with empty ID");

        match result.unwrap_err() {
            GrinderServiceError::ValidationError(msg) => {
                assert!(msg.contains("id cannot be empty"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_delete_grinder_success() {
        let pool = setup_test_db().await;

        // Create a grinder
        let request = create_valid_request();
        let created = create_grinder(&pool, request).await.unwrap();

        // Delete it
        let result = delete_grinder(&pool, &created.id).await;
        assert!(result.is_ok(), "Failed to delete grinder");

        // Verify it's deleted
        let get_result = get_grinder_by_id(&pool, &created.id).await;
        assert!(get_result.is_err(), "Grinder should be deleted");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_delete_grinder_not_found() {
        let pool = setup_test_db().await;

        let result = delete_grinder(&pool, "non-existent-id").await;
        assert!(result.is_err(), "Should fail with not found");

        match result.unwrap_err() {
            GrinderServiceError::NotFound(id) => {
                assert_eq!(id, "non-existent-id");
            }
            _ => panic!("Expected NotFound error"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_delete_grinder_empty_id() {
        let pool = setup_test_db().await;

        let result = delete_grinder(&pool, "").await;
        assert!(result.is_err(), "Should fail with empty ID");

        match result.unwrap_err() {
            GrinderServiceError::ValidationError(msg) => {
                assert!(msg.contains("id cannot be empty"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_grinder_service_error_to_error_response() {
        // Test ValidationError
        let validation_err = GrinderServiceError::ValidationError("test validation".to_string());
        let response = validation_err.to_error_response();
        assert!(response.error.contains("Validation failed"));
        assert!(response.error.contains("test validation"));

        // Test NotFound
        let not_found_err = GrinderServiceError::NotFound("test-id".to_string());
        let response = not_found_err.to_error_response();
        assert!(response.error.contains("not found"));
        assert!(response.error.contains("test-id"));
    }

    #[tokio::test]
    async fn test_service_layer_business_logic_integration() {
        let pool = setup_test_db().await;

        // Test complete workflow: create -> list -> get by id -> delete
        
        // CREATE multiple grinders
        let mut created_ids = Vec::new();
        for i in 0..3 {
            let mut request = create_valid_request();
            request.name = format!("Grinder {}", i);
            request.brand = format!("Brand {}", i);
            
            let grinder = create_grinder(&pool, request).await.unwrap();
            created_ids.push(grinder.id.clone());
        }

        // LIST grinders
        let list_response = get_grinders(&pool).await.unwrap();
        assert_eq!(list_response.grinders.len(), 3);
        
        // Verify they're sorted by created_at DESC (most recent first)
        for i in 0..2 {
            assert!(list_response.grinders[i].created_at >= list_response.grinders[i + 1].created_at);
        }

        // GET each grinder by ID
        for id in &created_ids {
            let grinder = get_grinder_by_id(&pool, id).await.unwrap();
            assert_eq!(grinder.id, *id);
            assert!(grinder.name.starts_with("Grinder"));
            assert!(grinder.brand.starts_with("Brand"));
        }

        // DELETE each grinder
        for id in &created_ids {
            let result = delete_grinder(&pool, id).await;
            assert!(result.is_ok(), "Failed to delete grinder {}", id);
        }

        // Verify all are deleted
        let final_list = get_grinders(&pool).await.unwrap();
        assert_eq!(final_list.grinders.len(), 0);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_validation_with_both_grinder_types() {
        let pool = setup_test_db().await;

        // Test Manual grinder
        let manual_request = CreateGrinderRequest {
            name: "C40 MK4".to_string(),
            brand: "Comandante".to_string(),
            grinder_type: "Manual".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };
        let result = create_grinder(&pool, manual_request).await;
        assert!(result.is_ok(), "Should accept Manual type");

        // Test Electric grinder
        let electric_request = CreateGrinderRequest {
            name: "Encore".to_string(),
            brand: "Baratza".to_string(),
            grinder_type: "Electric".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };
        let result = create_grinder(&pool, electric_request).await;
        assert!(result.is_ok(), "Should accept Electric type");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_grinder_with_step_scale() {
        let pool = setup_test_db().await;
        let request = CreateGrinderRequest {
            name: "C40 MK4".to_string(),
            brand: "Comandante".to_string(),
            grinder_type: "Manual".to_string(),
            scale_type: Some("step".to_string()),
            scale_min: Some("0".to_string()),
            scale_max: Some("40".to_string()),
        };

        let result = create_grinder(&pool, request).await;
        assert!(result.is_ok(), "Should accept step scale type");

        let grinder = result.unwrap();
        assert_eq!(grinder.scale_type, Some("step".to_string()));
        assert_eq!(grinder.scale_min, Some("0".to_string()));
        assert_eq!(grinder.scale_max, Some("40".to_string()));

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_grinder_with_sliding_scale() {
        let pool = setup_test_db().await;
        let request = CreateGrinderRequest {
            name: "Encore".to_string(),
            brand: "Baratza".to_string(),
            grinder_type: "Electric".to_string(),
            scale_type: Some("sliding".to_string()),
            scale_min: Some("1".to_string()),
            scale_max: Some("40".to_string()),
        };

        let result = create_grinder(&pool, request).await;
        assert!(result.is_ok(), "Should accept sliding scale type");

        let grinder = result.unwrap();
        assert_eq!(grinder.scale_type, Some("sliding".to_string()));

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_grinder_invalid_scale_type() {
        let pool = setup_test_db().await;
        let request = CreateGrinderRequest {
            name: "Test".to_string(),
            brand: "Test".to_string(),
            grinder_type: "Manual".to_string(),
            scale_type: Some("invalid".to_string()),
            scale_min: Some("0".to_string()),
            scale_max: Some("40".to_string()),
        };

        let result = create_grinder(&pool, request).await;
        assert!(result.is_err(), "Should fail with invalid scale type");

        match result.unwrap_err() {
            GrinderServiceError::ValidationError(msg) => {
                assert!(msg.contains("scale_type"));
                assert!(msg.contains("invalid"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_grinder_scale_type_without_min_max() {
        let pool = setup_test_db().await;
        let request = CreateGrinderRequest {
            name: "Test".to_string(),
            brand: "Test".to_string(),
            grinder_type: "Manual".to_string(),
            scale_type: Some("step".to_string()),
            scale_min: None,
            scale_max: None,
        };

        let result = create_grinder(&pool, request).await;
        assert!(result.is_err(), "Should fail without scale_min and scale_max");

        match result.unwrap_err() {
            GrinderServiceError::ValidationError(msg) => {
                assert!(msg.contains("scale_min"));
                assert!(msg.contains("scale_max"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }
}
