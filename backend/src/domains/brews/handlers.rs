// HTTP handlers for brew session endpoints

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::Deserialize;
use sqlx::SqlitePool;
use ts_rs::TS;

use crate::models::{BrewListResponse, BrewSession, CreateBrewRequest, ErrorResponse};
use super::service::{self as brew_service, BrewServiceError};

/// Query parameters for the GET /api/brews endpoint
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct BrewListQuery {
    pub page: Option<i32>,
    pub limit: Option<i32>,
}

/// Handler for POST /api/brews - Create a new brew session
pub async fn create_brew(
    State(pool): State<SqlitePool>,
    Json(request): Json<CreateBrewRequest>,
) -> Result<(StatusCode, Json<BrewSession>), (StatusCode, Json<ErrorResponse>)> {
    match brew_service::create_brew_session(&pool, request).await {
        Ok(brew_session) => Ok((StatusCode::CREATED, Json(brew_session))),
        Err(err @ BrewServiceError::ValidationError(_)) => {
            Err((StatusCode::BAD_REQUEST, Json(err.to_error_response())))
        }
        Err(err) => {
            eprintln!("Failed to create brew session: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to create brew session")),
            ))
        }
    }
}

/// Handler for GET /api/brews - Get paginated list of brew sessions
pub async fn get_brews(
    State(pool): State<SqlitePool>,
    Query(params): Query<BrewListQuery>,
) -> Result<Json<BrewListResponse>, (StatusCode, Json<ErrorResponse>)> {
    match brew_service::get_brew_sessions(&pool, params.page, params.limit).await {
        Ok(response) => Ok(Json(response)),
        Err(err @ BrewServiceError::InvalidPagination(_)) => Err((
            StatusCode::BAD_REQUEST,
            Json(err.to_error_response()),
        )),
        Err(err) => {
            eprintln!("Failed to retrieve brew sessions: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to retrieve brew sessions")),
            ))
        }
    }
}

/// Handler for GET /api/brews/:id - Get a specific brew session by ID
pub async fn get_brew_by_id(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<Json<BrewSession>, (StatusCode, Json<ErrorResponse>)> {
    match brew_service::get_brew_session_by_id(&pool, &id).await {
        Ok(brew_session) => Ok(Json(brew_session)),
        Err(err @ BrewServiceError::NotFound(_)) => Err((
            StatusCode::NOT_FOUND,
            Json(err.to_error_response()),
        )),
        Err(err @ BrewServiceError::ValidationError(_)) => Err((
            StatusCode::BAD_REQUEST,
            Json(err.to_error_response()),
        )),
        Err(err) => {
            eprintln!("Failed to retrieve brew session: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to retrieve brew session")),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::{init_db, init_test_db};
    use crate::models::CreateBrewRequest;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        Router,
    };
    use tower::ServiceExt;

    async fn setup_test_app() -> Router {
        let pool = init_test_db().await;

        Router::new()
            .route("/api/brews", axum::routing::post(create_brew))
            .route("/api/brews", axum::routing::get(get_brews))
            .route("/api/brews/:id", axum::routing::get(get_brew_by_id))
            .with_state(pool)
    }

    fn create_valid_request_json() -> String {
        serde_json::json!({
            "brewMethod": "Pour Over",
            "coffeeOrigin": "Ethiopia",
            "grinderUsed": "Comandante",
            "grindSize": "Medium-Fine",
            "grindRange": "15",
            "waterTemperature": 93.0,
            "brewTime": 180,
            "coffeeAmount": 20.0,
            "coffeeWaterRatio": "1:15",
            "rating": 4,
            "feedback": "Great brew with excellent flavor balance",
            "suggestions": "Try grinding slightly finer next time for more extraction",
            "isTemplate": false,
            "tastingNotes": "Floral notes with citrus finish"
        })
        .to_string()
    }

    #[tokio::test]
    async fn test_create_brew_success() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("POST")
            .uri("/api/brews")
            .header("content-type", "application/json")
            .body(Body::from(create_valid_request_json()))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let brew_session: BrewSession = serde_json::from_slice(&body).unwrap();

        assert!(!brew_session.id.is_empty());
        assert_eq!(brew_session.brew_method, "Pour Over");
        assert_eq!(brew_session.coffee_origin, "Ethiopia");
        assert_eq!(brew_session.water_temperature, 93.0);
        assert_eq!(brew_session.coffee_amount, Some(20.0));
        assert_eq!(brew_session.coffee_water_ratio, Some("1:15".to_string()));
        assert_eq!(brew_session.rating, Some(4));
        assert_eq!(brew_session.feedback, Some("Great brew with excellent flavor balance".to_string()));
        assert_eq!(brew_session.suggestions, Some("Try grinding slightly finer next time for more extraction".to_string()));
        assert_eq!(brew_session.is_template, false);
    }

    #[tokio::test]
    async fn test_create_brew_without_coffee_amount() {
        let app = setup_test_app().await;

        let request_json = serde_json::json!({
            "brewMethod": "Aeropress",
            "coffeeOrigin": "Colombia",
            "grinderUsed": "Baratza",
            "grindSize": "Medium",
            "grindRange": "20",
            "waterTemperature": 85.0,
            "brewTime": 120,
            "tastingNotes": "Smooth and balanced"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/brews")
            .header("content-type", "application/json")
            .body(Body::from(request_json))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let brew_session: BrewSession = serde_json::from_slice(&body).unwrap();

        assert_eq!(brew_session.brew_method, "Aeropress");
        assert_eq!(brew_session.coffee_amount, None);
        assert_eq!(brew_session.coffee_water_ratio, None);
        assert_eq!(brew_session.rating, None);
        assert_eq!(brew_session.feedback, None);
        assert_eq!(brew_session.suggestions, None);
        assert_eq!(brew_session.is_template, false);
    }

    #[tokio::test]
    async fn test_create_brew_validation_error() {
        let app = setup_test_app().await;

        let invalid_request = serde_json::json!({
            "brewMethod": "",
            "coffeeOrigin": "Ethiopia",
            "grinderUsed": "Comandante",
            "grindSize": "Medium-Fine",
            "grindRange": "15",
            "waterTemperature": 150.0,
            "brewTime": -10,
            "coffeeAmount": -5.0,
            "coffeeWaterRatio": "invalid_ratio",
            "tastingNotes": "Test"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/brews")
            .header("content-type", "application/json")
            .body(Body::from(invalid_request))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert!(error_response.error.contains("Validation failed"));
    }

    #[tokio::test]
    async fn test_get_brews_empty_list() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/brews")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let brew_list: BrewListResponse = serde_json::from_slice(&body).unwrap();

        assert_eq!(brew_list.brews.len(), 0);
        assert_eq!(brew_list.total, 0);
        assert_eq!(brew_list.page, 1);
        assert_eq!(brew_list.limit, 20);
    }

    #[tokio::test]
    async fn test_get_brews_with_pagination() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/brews?page=2&limit=5")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let brew_list: BrewListResponse = serde_json::from_slice(&body).unwrap();

        assert_eq!(brew_list.page, 2);
        assert_eq!(brew_list.limit, 5);
    }

    #[tokio::test]
    async fn test_get_brews_invalid_pagination() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/brews?page=0&limit=200")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert!(error_response.error.contains("Invalid pagination"));
    }

    #[tokio::test]
    async fn test_get_brew_by_id_not_found() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/brews/non-existent-id")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert!(error_response.error.contains("not found"));
    }

    #[tokio::test]
    async fn test_get_brew_by_id_empty_id() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/brews/")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        // This should result in a 404 because the route doesn't match
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_create_and_retrieve_brew_integration() {
        let pool = init_test_db().await;

        // Create a brew session using the service directly
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: Some(18.5),
            coffee_water_ratio: Some("1:16".to_string()),
            rating: Some(5),
            feedback: Some("Perfect extraction with amazing clarity".to_string()),
            suggestions: Some("This recipe is perfect, no changes needed".to_string()),
            is_template: Some(true),
            tasting_notes: "Floral notes with citrus finish".to_string(),
        };

        let created_brew = crate::domains::brews::service::create_brew_session(&pool, request)
            .await
            .unwrap();

        // Test the get_brew_by_id handler
        let app = Router::new()
            .route("/api/brews/:id", axum::routing::get(get_brew_by_id))
            .with_state(pool);

        let get_request = Request::builder()
            .method("GET")
            .uri(&format!("/api/brews/{}", created_brew.id))
            .body(Body::empty())
            .unwrap();

        let get_response = app.oneshot(get_request).await.unwrap();
        assert_eq!(get_response.status(), StatusCode::OK);

        let get_body = axum::body::to_bytes(get_response.into_body(), usize::MAX)
            .await
            .unwrap();
        let retrieved_brew: BrewSession = serde_json::from_slice(&get_body).unwrap();

        assert_eq!(retrieved_brew.id, created_brew.id);
        assert_eq!(retrieved_brew.brew_method, created_brew.brew_method);
    }

    #[tokio::test]
    async fn test_create_brew_with_rating_and_feedback() {
        let app = setup_test_app().await;

        let request_json = serde_json::json!({
            "brewMethod": "V60",
            "coffeeOrigin": "Kenya",
            "grinderUsed": "Comandante",
            "grindSize": "Medium",
            "grindRange": "18",
            "waterTemperature": 92.0,
            "brewTime": 240,
            "coffeeAmount": 22.0,
            "coffeeWaterRatio": "1:16",
            "rating": 5,
            "feedback": "Exceptional brew with perfect balance and clarity",
            "tastingNotes": "Bright acidity with black currant notes"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/brews")
            .header("content-type", "application/json")
            .body(Body::from(request_json))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let brew_session: BrewSession = serde_json::from_slice(&body).unwrap();

        assert_eq!(brew_session.brew_method, "V60");
        assert_eq!(brew_session.rating, Some(5));
        assert_eq!(brew_session.feedback, Some("Exceptional brew with perfect balance and clarity".to_string()));
    }

    #[tokio::test]
    async fn test_create_brew_rating_validation_error() {
        let app = setup_test_app().await;

        let invalid_request = serde_json::json!({
            "brewMethod": "Pour Over",
            "coffeeOrigin": "Ethiopia",
            "grinderUsed": "Comandante",
            "grindSize": "Medium-Fine",
            "grindRange": "15",
            "waterTemperature": 93.0,
            "brewTime": 180,
            "rating": 6, // Invalid rating
            "feedback": "Good brew",
            "tastingNotes": "Test"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/brews")
            .header("content-type", "application/json")
            .body(Body::from(invalid_request))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert!(error_response.error.contains("Validation failed"));
        assert!(error_response.error.contains("rating must be between 1-5"));
    }

    #[tokio::test]
    async fn test_create_brew_feedback_validation_error() {
        let app = setup_test_app().await;

        let invalid_request = serde_json::json!({
            "brewMethod": "Pour Over",
            "coffeeOrigin": "Ethiopia",
            "grinderUsed": "Comandante",
            "grindSize": "Medium-Fine",
            "grindRange": "15",
            "waterTemperature": 93.0,
            "brewTime": 180,
            "rating": 4,
            "feedback": "a".repeat(1001), // Too long feedback
            "tastingNotes": "Test"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/brews")
            .header("content-type", "application/json")
            .body(Body::from(invalid_request))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert!(error_response.error.contains("Validation failed"));
        assert!(error_response.error.contains("feedback must be 1000 characters or less"));
    }

    #[tokio::test]
    async fn test_create_brew_empty_feedback_validation_error() {
        let app = setup_test_app().await;

        let invalid_request = serde_json::json!({
            "brewMethod": "Pour Over",
            "coffeeOrigin": "Ethiopia",
            "grinderUsed": "Comandante",
            "grindSize": "Medium-Fine",
            "grindRange": "15",
            "waterTemperature": 93.0,
            "brewTime": 180,
            "rating": 4,
            "feedback": "", // Empty feedback
            "tastingNotes": "Test"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/brews")
            .header("content-type", "application/json")
            .body(Body::from(invalid_request))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert!(error_response.error.contains("Validation failed"));
        assert!(error_response.error.contains("feedback cannot be empty if provided"));
    }

    #[tokio::test]
    async fn test_create_brew_suggestions_validation_error() {
        let app = setup_test_app().await;

        let invalid_request = serde_json::json!({
            "brewMethod": "Pour Over",
            "coffeeOrigin": "Ethiopia",
            "grinderUsed": "Comandante",
            "grindSize": "Medium-Fine",
            "grindRange": "15",
            "waterTemperature": 93.0,
            "brewTime": 180,
            "rating": 4,
            "feedback": "Good brew",
            "suggestions": "a".repeat(1001), // Too long suggestions
            "tastingNotes": "Test"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/brews")
            .header("content-type", "application/json")
            .body(Body::from(invalid_request))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert!(error_response.error.contains("Validation failed"));
        assert!(error_response.error.contains("suggestions must be 1000 characters or less"));
    }
}
/// Handler for GET /api/brews/templates - Get all brew sessions marked as templates
pub async fn get_brew_templates(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<BrewSession>>, (StatusCode, Json<ErrorResponse>)> {
    match brew_service::get_brew_templates(&pool).await {
        Ok(templates) => Ok(Json(templates)),
        Err(err) => {
            eprintln!("Failed to retrieve brew templates: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to retrieve brew templates")),
            ))
        }
    }
}
#[cfg(test)]
mod template_tests {
    use super::*;
    use crate::repository::{init_db, init_test_db};
    use axum::{Router, body::Body, extract::Request};
    use tower::ServiceExt;

    async fn setup_test_app() -> Router {
        let pool = init_test_db().await;

        Router::new()
            .route("/api/brews", axum::routing::post(create_brew))
            .route("/api/brews", axum::routing::get(get_brews))
            .route("/api/brews/:id", axum::routing::get(get_brew_by_id))
            .route("/api/brews/templates", axum::routing::get(get_brew_templates))
            .with_state(pool)
    }

    #[tokio::test]
    async fn test_get_brew_templates_empty() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/brews/templates")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let templates: Vec<BrewSession> = serde_json::from_slice(&body).unwrap();

        assert_eq!(templates.len(), 0);
    }

    #[tokio::test]
    async fn test_create_and_get_brew_template() {
        let pool = init_test_db().await;

        // Create a template brew session
        let template_request = CreateBrewRequest {
            brew_method: "Perfect V60 Recipe".to_string(),
            coffee_origin: "Ethiopia Yirgacheffe".to_string(),
            grinder_used: "Comandante C40".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 240,
            coffee_amount: Some(22.0),
            coffee_water_ratio: Some("1:16".to_string()),
            rating: Some(5),
            feedback: Some("Perfect extraction, amazing clarity".to_string()),
            suggestions: Some("This is the perfect recipe, don't change anything".to_string()),
            is_template: Some(true),
            tasting_notes: "Bright acidity, floral notes, clean finish".to_string(),
        };

        let created_template = crate::domains::brews::service::create_brew_session(&pool, template_request)
            .await
            .unwrap();

        // Create a regular brew session (should not appear in templates)
        let regular_request = CreateBrewRequest {
            brew_method: "Regular Brew".to_string(),
            coffee_origin: "Colombia".to_string(),
            grinder_used: "Baratza".to_string(),
            grind_size: "Medium".to_string(),
            grind_range: "20".to_string(),
            water_temperature: 90.0,
            brew_time: 180,
            coffee_amount: Some(20.0),
            coffee_water_ratio: Some("1:15".to_string()),
            rating: Some(3),
            feedback: Some("Good but not perfect".to_string()),
            suggestions: Some("Try finer grind".to_string()),
            is_template: Some(false),
            tasting_notes: "Balanced".to_string(),
        };

        crate::domains::brews::service::create_brew_session(&pool, regular_request)
            .await
            .unwrap();

        // Test the get_brew_templates handler
        let app = Router::new()
            .route("/api/brews/templates", axum::routing::get(get_brew_templates))
            .with_state(pool);

        let get_request = Request::builder()
            .method("GET")
            .uri("/api/brews/templates")
            .body(Body::empty())
            .unwrap();

        let get_response = app.oneshot(get_request).await.unwrap();
        assert_eq!(get_response.status(), StatusCode::OK);

        let get_body = axum::body::to_bytes(get_response.into_body(), usize::MAX)
            .await
            .unwrap();
        let templates: Vec<BrewSession> = serde_json::from_slice(&get_body).unwrap();

        assert_eq!(templates.len(), 1);
        assert_eq!(templates[0].id, created_template.id);
        assert_eq!(templates[0].brew_method, "Perfect V60 Recipe");
        assert_eq!(templates[0].is_template, true);
    }
}
