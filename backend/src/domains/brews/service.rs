// Business logic for brew session operations

use sqlx::SqlitePool;

use crate::models::{BrewListResponse, BrewSession, CreateBrewRequest, ErrorResponse};
use super::repository as brew_repository;

/// Service error type for business logic errors
#[derive(Debug, thiserror::Error)]
pub enum BrewServiceError {
    #[error("Validation failed: {0}")]
    ValidationError(String),
    #[error("Brew session not found with id: {0}")]
    NotFound(String),
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
    #[error("Invalid pagination parameters: {0}")]
    InvalidPagination(String),
}

impl BrewServiceError {
    /// Converts service error to HTTP error response
    pub fn to_error_response(&self) -> ErrorResponse {
        match self {
            BrewServiceError::ValidationError(msg) => {
                ErrorResponse::new(format!("Validation failed: {}", msg))
            }
            BrewServiceError::NotFound(id) => {
                ErrorResponse::new(format!("Brew session not found with id: {}", id))
            }
            BrewServiceError::DatabaseError(err) => {
                ErrorResponse::new(format!("Database error: {}", err))
            }
            BrewServiceError::InvalidPagination(msg) => {
                ErrorResponse::new(format!("Invalid pagination parameters: {}", msg))
            }
        }
    }
}

/// Creates a new brew session with validation
/// Validates the request data before saving to database
pub async fn create_brew_session(
    pool: &SqlitePool,
    request: CreateBrewRequest,
) -> Result<BrewSession, BrewServiceError> {
    // Validate the request data
    if let Err(validation_errors) = request.validate() {
        let error_msg = validation_errors.join(", ");
        return Err(BrewServiceError::ValidationError(error_msg));
    }

    // Create the brew session via repository
    let brew_session = brew_repository::create_brew(pool, request).await?;

    Ok(brew_session)
}

/// Retrieves a paginated list of brew sessions with validation
/// Validates pagination parameters and applies business rules
pub async fn get_brew_sessions(
    pool: &SqlitePool,
    page: Option<i32>,
    limit: Option<i32>,
) -> Result<BrewListResponse, BrewServiceError> {
    // Apply default pagination values and validate
    let page = page.unwrap_or(1);
    let limit = limit.unwrap_or(20);

    // Validate pagination parameters
    if page < 1 {
        return Err(BrewServiceError::InvalidPagination(format!(
            "page must be >= 1, got {}",
            page
        )));
    }

    if !(1..=100).contains(&limit) {
        return Err(BrewServiceError::InvalidPagination(format!(
            "limit must be between 1-100, got {}",
            limit
        )));
    }

    // Retrieve brew sessions from repository
    let (brews, total) = brew_repository::get_brews(pool, page, limit).await?;

    Ok(BrewListResponse {
        brews,
        total,
        page,
        limit,
    })
}

/// Retrieves a specific brew session by ID
/// Returns NotFound error if the brew session doesn't exist
pub async fn get_brew_session_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<BrewSession, BrewServiceError> {
    // Validate ID is not empty
    if id.trim().is_empty() {
        return Err(BrewServiceError::ValidationError(
            "brew session id cannot be empty".to_string(),
        ));
    }

    // Retrieve brew session from repository
    let brew_session = brew_repository::get_brew_by_id(pool, id).await?;

    match brew_session {
        Some(brew) => Ok(brew),
        None => Err(BrewServiceError::NotFound(id.to_string())),
    }
}

/// Retrieves all brew sessions marked as templates
/// Returns templates sorted by created_at descending
pub async fn get_brew_templates(
    pool: &SqlitePool,
) -> Result<Vec<BrewSession>, BrewServiceError> {
    // Retrieve templates from repository
    let templates = brew_repository::get_brew_templates(pool).await?;
    Ok(templates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::{init_db, init_test_db};

    async fn setup_test_db() -> SqlitePool {
        let pool = init_test_db().await;
        pool
    }

    fn create_valid_request() -> CreateBrewRequest {
        CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: Some(20.0),
            coffee_water_ratio: Some("1:15".to_string()),
            rating: Some(4),
            feedback: Some("Great brew with excellent flavor balance".to_string()),
            suggestions: Some("Try grinding slightly finer next time for more extraction".to_string()),
            is_template: Some(false),
            tasting_notes: "Floral notes with citrus finish".to_string(),
        }
    }

    #[tokio::test]
    async fn test_create_brew_session_success() {
        let pool = setup_test_db().await;
        let request = create_valid_request();

        let result = create_brew_session(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew session");

        let brew = result.unwrap();
        assert!(!brew.id.is_empty(), "ID should be generated");
        assert_eq!(brew.brew_method, request.brew_method);
        assert_eq!(brew.coffee_origin, request.coffee_origin);
        assert_eq!(brew.water_temperature, request.water_temperature);
        assert_eq!(brew.coffee_amount, request.coffee_amount);
        assert_eq!(brew.coffee_water_ratio, request.coffee_water_ratio);
        assert_eq!(brew.rating, request.rating);
        assert_eq!(brew.feedback, request.feedback);
        assert_eq!(brew.suggestions, request.suggestions);
        assert_eq!(brew.is_template, request.is_template.unwrap_or(false));

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_validation_error() {
        let pool = setup_test_db().await;
        let mut request = create_valid_request();
        request.water_temperature = 150.0; // Invalid temperature

        let result = create_brew_session(&pool, request).await;
        assert!(result.is_err(), "Should fail validation");

        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("water_temperature"));
                assert!(msg.contains("150"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_multiple_validation_errors() {
        let pool = setup_test_db().await;
        let request = CreateBrewRequest {
            brew_method: "".to_string(), // Empty
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "".to_string(), // Empty
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: -10.0, // Invalid
            brew_time: 180,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,
            tasting_notes: "Test".to_string(),
        };

        let result = create_brew_session(&pool, request).await;
        assert!(result.is_err(), "Should fail validation");

        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("brew_method"));
                assert!(msg.contains("grinder_used"));
                assert!(msg.contains("water_temperature"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_sessions_default_pagination() {
        let pool = setup_test_db().await;

        // Create a few brew sessions
        for i in 0..5 {
            let mut request = create_valid_request();
            request.brew_method = format!("Method {}", i);
            create_brew_session(&pool, request).await.unwrap();
        }

        let result = get_brew_sessions(&pool, None, None).await;
        assert!(result.is_ok(), "Failed to get brew sessions");

        let response = result.unwrap();
        assert_eq!(response.page, 1, "Default page should be 1");
        assert_eq!(response.limit, 20, "Default limit should be 20");
        assert_eq!(response.total, 5, "Total should be 5");
        assert_eq!(response.brews.len(), 5, "Should return all 5 brews");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_sessions_custom_pagination() {
        let pool = setup_test_db().await;

        // Create 25 brew sessions
        for i in 0..25 {
            let mut request = create_valid_request();
            request.brew_method = format!("Method {}", i);
            create_brew_session(&pool, request).await.unwrap();
        }

        // Test first page with limit 10
        let result = get_brew_sessions(&pool, Some(1), Some(10)).await;
        assert!(result.is_ok(), "Failed to get first page");

        let response = result.unwrap();
        assert_eq!(response.page, 1);
        assert_eq!(response.limit, 10);
        assert_eq!(response.total, 25);
        assert_eq!(response.brews.len(), 10);

        // Test second page
        let result = get_brew_sessions(&pool, Some(2), Some(10)).await;
        assert!(result.is_ok(), "Failed to get second page");

        let response = result.unwrap();
        assert_eq!(response.page, 2);
        assert_eq!(response.limit, 10);
        assert_eq!(response.total, 25);
        assert_eq!(response.brews.len(), 10);

        // Test third page (partial)
        let result = get_brew_sessions(&pool, Some(3), Some(10)).await;
        assert!(result.is_ok(), "Failed to get third page");

        let response = result.unwrap();
        assert_eq!(response.page, 3);
        assert_eq!(response.limit, 10);
        assert_eq!(response.total, 25);
        assert_eq!(response.brews.len(), 5);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_sessions_invalid_page() {
        let pool = setup_test_db().await;

        let result = get_brew_sessions(&pool, Some(0), Some(20)).await;
        assert!(result.is_err(), "Should fail with invalid page");

        match result.unwrap_err() {
            BrewServiceError::InvalidPagination(msg) => {
                assert!(msg.contains("page must be >= 1"));
                assert!(msg.contains("0"));
            }
            _ => panic!("Expected InvalidPagination error"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_sessions_invalid_limit_too_small() {
        let pool = setup_test_db().await;

        let result = get_brew_sessions(&pool, Some(1), Some(0)).await;
        assert!(result.is_err(), "Should fail with invalid limit");

        match result.unwrap_err() {
            BrewServiceError::InvalidPagination(msg) => {
                assert!(msg.contains("limit must be between 1-100"));
                assert!(msg.contains("0"));
            }
            _ => panic!("Expected InvalidPagination error"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_sessions_invalid_limit_too_large() {
        let pool = setup_test_db().await;

        let result = get_brew_sessions(&pool, Some(1), Some(101)).await;
        assert!(result.is_err(), "Should fail with invalid limit");

        match result.unwrap_err() {
            BrewServiceError::InvalidPagination(msg) => {
                assert!(msg.contains("limit must be between 1-100"));
                assert!(msg.contains("101"));
            }
            _ => panic!("Expected InvalidPagination error"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_sessions_empty_database() {
        let pool = setup_test_db().await;

        let result = get_brew_sessions(&pool, Some(1), Some(20)).await;
        assert!(result.is_ok(), "Should succeed with empty database");

        let response = result.unwrap();
        assert_eq!(response.page, 1);
        assert_eq!(response.limit, 20);
        assert_eq!(response.total, 0);
        assert_eq!(response.brews.len(), 0);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_session_by_id_success() {
        let pool = setup_test_db().await;

        // Create a brew session
        let request = create_valid_request();
        let created = create_brew_session(&pool, request).await.unwrap();

        // Retrieve it by ID
        let result = get_brew_session_by_id(&pool, &created.id).await;
        assert!(result.is_ok(), "Failed to get brew session by ID");

        let brew = result.unwrap();
        assert_eq!(brew.id, created.id);
        assert_eq!(brew.brew_method, created.brew_method);
        assert_eq!(brew.coffee_origin, created.coffee_origin);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_session_by_id_not_found() {
        let pool = setup_test_db().await;

        let result = get_brew_session_by_id(&pool, "non-existent-id").await;
        assert!(result.is_err(), "Should fail with not found");

        match result.unwrap_err() {
            BrewServiceError::NotFound(id) => {
                assert_eq!(id, "non-existent-id");
            }
            _ => panic!("Expected NotFound error"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_session_by_id_empty_id() {
        let pool = setup_test_db().await;

        let result = get_brew_session_by_id(&pool, "").await;
        assert!(result.is_err(), "Should fail with empty ID");

        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("id cannot be empty"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_session_by_id_whitespace_id() {
        let pool = setup_test_db().await;

        let result = get_brew_session_by_id(&pool, "   ").await;
        assert!(result.is_err(), "Should fail with whitespace-only ID");

        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("id cannot be empty"));
            }
            _ => panic!("Expected ValidationError"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_brew_service_error_to_error_response() {
        // Test ValidationError
        let validation_err = BrewServiceError::ValidationError("test validation".to_string());
        let response = validation_err.to_error_response();
        assert!(response.error.contains("Validation failed"));
        assert!(response.error.contains("test validation"));

        // Test NotFound
        let not_found_err = BrewServiceError::NotFound("test-id".to_string());
        let response = not_found_err.to_error_response();
        assert!(response.error.contains("not found"));
        assert!(response.error.contains("test-id"));

        // Test InvalidPagination
        let pagination_err = BrewServiceError::InvalidPagination("test pagination".to_string());
        let response = pagination_err.to_error_response();
        assert!(response.error.contains("Invalid pagination"));
        assert!(response.error.contains("test pagination"));
    }

    #[tokio::test]
    async fn test_service_layer_business_logic_integration() {
        let pool = setup_test_db().await;

        // Test complete workflow: create -> list -> get by id
        
        // CREATE multiple brew sessions
        let mut created_ids = Vec::new();
        for i in 0..3 {
            let mut request = create_valid_request();
            request.brew_method = format!("Method {}", i);
            request.coffee_origin = format!("Origin {}", i);
            
            let brew = create_brew_session(&pool, request).await.unwrap();
            created_ids.push(brew.id.clone());
        }

        // LIST brew sessions
        let list_response = get_brew_sessions(&pool, Some(1), Some(10)).await.unwrap();
        assert_eq!(list_response.total, 3);
        assert_eq!(list_response.brews.len(), 3);
        
        // Verify they're sorted by created_at DESC (most recent first)
        for i in 0..2 {
            assert!(list_response.brews[i].created_at >= list_response.brews[i + 1].created_at);
        }

        // GET each brew session by ID
        for id in &created_ids {
            let brew = get_brew_session_by_id(&pool, id).await.unwrap();
            assert_eq!(brew.id, *id);
            assert!(brew.brew_method.starts_with("Method"));
            assert!(brew.coffee_origin.starts_with("Origin"));
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_pagination_boundary_conditions() {
        let pool = setup_test_db().await;

        // Create exactly 20 brew sessions
        for i in 0..20 {
            let mut request = create_valid_request();
            request.brew_method = format!("Method {:02}", i);
            create_brew_session(&pool, request).await.unwrap();
        }

        // Test page 1 with limit 20 (should get all)
        let response = get_brew_sessions(&pool, Some(1), Some(20)).await.unwrap();
        assert_eq!(response.brews.len(), 20);
        assert_eq!(response.total, 20);

        // Test page 2 with limit 20 (should get none)
        let response = get_brew_sessions(&pool, Some(2), Some(20)).await.unwrap();
        assert_eq!(response.brews.len(), 0);
        assert_eq!(response.total, 20);

        // Test page 1 with limit 21 (should get all 20)
        let response = get_brew_sessions(&pool, Some(1), Some(21)).await.unwrap();
        assert_eq!(response.brews.len(), 20);
        assert_eq!(response.total, 20);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_suggestions_validation_success() {
        let pool = setup_test_db().await;
        
        // Test valid suggestions
        let long_string = "a".repeat(1000);
        let valid_suggestions = vec![
            "Try grinding finer next time",
            &long_string, // Exactly 1000 characters
            "Increase water temperature by 2°C for better extraction",
        ];
        
        for (i, suggestions) in valid_suggestions.iter().enumerate() {
            let mut request = create_valid_request();
            request.suggestions = Some(suggestions.to_string());
            request.brew_method = format!("Method {}", i); // Make unique
            
            let result = create_brew_session(&pool, request).await;
            assert!(result.is_ok(), "Suggestions should be valid: {}", suggestions);
            
            let brew = result.unwrap();
            assert_eq!(brew.suggestions, Some(suggestions.to_string()));
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_suggestions_validation_too_long() {
        let pool = setup_test_db().await;
        
        let mut request = create_valid_request();
        request.suggestions = Some("a".repeat(1001)); // 1001 characters - too long
        
        let result = create_brew_session(&pool, request).await;
        assert!(result.is_err(), "Suggestions should be invalid when too long");
        
        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("suggestions must be 1000 characters or less"));
            }
            _ => panic!("Expected ValidationError for long suggestions"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_suggestions_validation_empty() {
        let pool = setup_test_db().await;
        
        let mut request = create_valid_request();
        request.suggestions = Some("".to_string()); // Empty suggestions
        
        let result = create_brew_session(&pool, request).await;
        assert!(result.is_err(), "Empty suggestions should be invalid");
        
        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("suggestions cannot be empty if provided"));
            }
            _ => panic!("Expected ValidationError for empty suggestions"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_without_suggestions() {
        let pool = setup_test_db().await;
        
        let mut request = create_valid_request();
        request.suggestions = None;
        
        let result = create_brew_session(&pool, request.clone()).await;
        assert!(result.is_ok(), "Should succeed without suggestions");
        
        let brew = result.unwrap();
        assert_eq!(brew.suggestions, None);
        assert_eq!(brew.brew_method, request.brew_method);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_templates_service() {
        let pool = setup_test_db().await;

        // Create a mix of regular and template brew sessions
        let mut regular_request = create_valid_request();
        regular_request.brew_method = "Regular Brew".to_string();
        regular_request.is_template = Some(false);
        create_brew_session(&pool, regular_request).await.unwrap();

        let mut template_request = create_valid_request();
        template_request.brew_method = "Template Brew".to_string();
        template_request.is_template = Some(true);
        create_brew_session(&pool, template_request).await.unwrap();

        // Get templates via service
        let result = get_brew_templates(&pool).await;
        assert!(result.is_ok(), "Failed to get templates via service");

        let templates = result.unwrap();
        assert_eq!(templates.len(), 1, "Should return only template sessions");
        assert_eq!(templates[0].brew_method, "Template Brew");
        assert_eq!(templates[0].is_template, true);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_as_template() {
        let pool = setup_test_db().await;
        
        let mut request = create_valid_request();
        request.is_template = Some(true);
        request.brew_method = "My Perfect V60 Recipe".to_string();

        let result = create_brew_session(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create template brew session");

        let brew = result.unwrap();
        assert_eq!(brew.is_template, true);
        assert_eq!(brew.brew_method, "My Perfect V60 Recipe");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_default_not_template() {
        let pool = setup_test_db().await;
        
        let mut request = create_valid_request();
        request.is_template = None; // Should default to false

        let result = create_brew_session(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create regular brew session");

        let brew = result.unwrap();
        assert_eq!(brew.is_template, false);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_rating_validation_success() {
        let pool = setup_test_db().await;
        
        // Test all valid rating values (1-5)
        for rating in 1..=5 {
            let mut request = create_valid_request();
            request.rating = Some(rating);
            request.brew_method = format!("Method {}", rating); // Make unique
            
            let result = create_brew_session(&pool, request).await;
            assert!(result.is_ok(), "Rating {} should be valid", rating);
            
            let brew = result.unwrap();
            assert_eq!(brew.rating, Some(rating));
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_rating_validation_invalid() {
        let pool = setup_test_db().await;
        
        // Test invalid rating values
        let invalid_ratings = vec![0, 6, -1, 10];
        
        for rating in invalid_ratings {
            let mut request = create_valid_request();
            request.rating = Some(rating);
            
            let result = create_brew_session(&pool, request).await;
            assert!(result.is_err(), "Rating {} should be invalid", rating);
            
            match result.unwrap_err() {
                BrewServiceError::ValidationError(msg) => {
                    assert!(msg.contains("rating must be between 1-5"));
                    assert!(msg.contains(&rating.to_string()));
                }
                _ => panic!("Expected ValidationError for rating {}", rating),
            }
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_feedback_validation_success() {
        let pool = setup_test_db().await;
        
        // Test valid feedback
        let long_string = "a".repeat(1000);
        let valid_feedbacks = vec![
            "Great brew!",
            &long_string, // Exactly 1000 characters
            "Perfect extraction with amazing clarity and balanced flavor profile.",
        ];
        
        for (i, feedback) in valid_feedbacks.iter().enumerate() {
            let mut request = create_valid_request();
            request.feedback = Some(feedback.to_string());
            request.brew_method = format!("Method {}", i); // Make unique
            
            let result = create_brew_session(&pool, request).await;
            assert!(result.is_ok(), "Feedback should be valid: {}", feedback);
            
            let brew = result.unwrap();
            assert_eq!(brew.feedback, Some(feedback.to_string()));
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_feedback_validation_too_long() {
        let pool = setup_test_db().await;
        
        let mut request = create_valid_request();
        request.feedback = Some("a".repeat(1001)); // 1001 characters - too long
        
        let result = create_brew_session(&pool, request).await;
        assert!(result.is_err(), "Feedback should be invalid when too long");
        
        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("feedback must be 1000 characters or less"));
            }
            _ => panic!("Expected ValidationError for long feedback"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_feedback_validation_empty() {
        let pool = setup_test_db().await;
        
        let mut request = create_valid_request();
        request.feedback = Some("".to_string()); // Empty feedback
        
        let result = create_brew_session(&pool, request).await;
        assert!(result.is_err(), "Empty feedback should be invalid");
        
        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("feedback cannot be empty if provided"));
            }
            _ => panic!("Expected ValidationError for empty feedback"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_feedback_validation_whitespace() {
        let pool = setup_test_db().await;
        
        let mut request = create_valid_request();
        request.feedback = Some("   ".to_string()); // Whitespace-only feedback
        
        let result = create_brew_session(&pool, request).await;
        assert!(result.is_err(), "Whitespace-only feedback should be invalid");
        
        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("feedback cannot be empty if provided"));
            }
            _ => panic!("Expected ValidationError for whitespace feedback"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_without_rating_and_feedback() {
        let pool = setup_test_db().await;
        
        let mut request = create_valid_request();
        request.rating = None;
        request.feedback = None;
        
        let result = create_brew_session(&pool, request.clone()).await;
        assert!(result.is_ok(), "Should succeed without rating and feedback");
        
        let brew = result.unwrap();
        assert_eq!(brew.rating, None);
        assert_eq!(brew.feedback, None);
        assert_eq!(brew.brew_method, request.brew_method);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_session_rating_and_feedback_combined_validation() {
        let pool = setup_test_db().await;
        
        // Test multiple validation errors including rating and feedback
        let request = CreateBrewRequest {
            brew_method: "".to_string(), // Empty - invalid
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 150.0, // Invalid temperature
            brew_time: 180,
            coffee_amount: Some(20.0),
            coffee_water_ratio: Some("1:15".to_string()),
            rating: Some(10), // Invalid rating
            feedback: Some("a".repeat(1001)), // Too long feedback
            suggestions: None,
            is_template: None,
            tasting_notes: "Test".to_string(),
        };
        
        let result = create_brew_session(&pool, request).await;
        assert!(result.is_err(), "Should fail with multiple validation errors");
        
        match result.unwrap_err() {
            BrewServiceError::ValidationError(msg) => {
                assert!(msg.contains("brew_method"));
                assert!(msg.contains("water_temperature"));
                assert!(msg.contains("rating must be between 1-5"));
                assert!(msg.contains("feedback must be 1000 characters or less"));
            }
            _ => panic!("Expected ValidationError with multiple issues"),
        }

        pool.close().await;
    }

    #[tokio::test]
    async fn test_validation_with_boundary_values() {
        let pool = setup_test_db().await;

        // Test minimum valid temperature (0°C)
        let mut request = create_valid_request();
        request.water_temperature = 0.0;
        let result = create_brew_session(&pool, request).await;
        assert!(result.is_ok(), "Should accept 0°C");

        // Test maximum valid temperature (100°C)
        let mut request = create_valid_request();
        request.water_temperature = 100.0;
        let result = create_brew_session(&pool, request).await;
        assert!(result.is_ok(), "Should accept 100°C");

        // Test minimum valid brew time (1 second)
        let mut request = create_valid_request();
        request.brew_time = 1;
        let result = create_brew_session(&pool, request).await;
        assert!(result.is_ok(), "Should accept 1 second brew time");

        pool.close().await;
    }
}
