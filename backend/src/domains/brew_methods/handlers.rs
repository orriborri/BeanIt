// HTTP handlers for brew method endpoints

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use sqlx::SqlitePool;

use crate::models::{BrewMethod, CreateBrewMethodRequest, BrewMethodListResponse, ErrorResponse};
use super::service::{self as brew_method_service, BrewMethodServiceError};

/// Handler for POST /api/brew-methods - Create a new brew method
#[utoipa::path(
    post,
    path = "/api/brew-methods",
    tag = "brew-methods",
    request_body = CreateBrewMethodRequest,
    responses(
        (status = 201, description = "Brew method created successfully", body = BrewMethod),
        (status = 400, description = "Validation error", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_brew_method(
    State(pool): State<SqlitePool>,
    Json(request): Json<CreateBrewMethodRequest>,
) -> Result<(StatusCode, Json<BrewMethod>), (StatusCode, Json<ErrorResponse>)> {
    match brew_method_service::create_brew_method(&pool, request).await {
        Ok(brew_method) => Ok((StatusCode::CREATED, Json(brew_method))),
        Err(err @ BrewMethodServiceError::ValidationError(_)) => {
            Err((StatusCode::BAD_REQUEST, Json(err.to_error_response())))
        }
        Err(err) => {
            eprintln!("Failed to create brew method: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to create brew method")),
            ))
        }
    }
}

/// Handler for GET /api/brew-methods - Get all brew methods
#[utoipa::path(
    get,
    path = "/api/brew-methods",
    tag = "brew-methods",
    responses(
        (status = 200, description = "List of brew methods", body = BrewMethodListResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_brew_methods(
    State(pool): State<SqlitePool>,
) -> Result<Json<BrewMethodListResponse>, (StatusCode, Json<ErrorResponse>)> {
    match brew_method_service::get_brew_methods(&pool).await {
        Ok(response) => Ok(Json(response)),
        Err(err) => {
            eprintln!("Failed to retrieve brew methods: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to retrieve brew methods")),
            ))
        }
    }
}

/// Handler for GET /api/brew-methods/:id - Get a specific brew method by ID
#[utoipa::path(
    get,
    path = "/api/brew-methods/{id}",
    tag = "brew-methods",
    params(
        ("id" = String, Path, description = "Brew method ID")
    ),
    responses(
        (status = 200, description = "Brew method found", body = BrewMethod),
        (status = 404, description = "Brew method not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_brew_method_by_id(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<Json<BrewMethod>, (StatusCode, Json<ErrorResponse>)> {
    match brew_method_service::get_brew_method_by_id(&pool, &id).await {
        Ok(brew_method) => Ok(Json(brew_method)),
        Err(err @ BrewMethodServiceError::NotFound(_)) => Err((
            StatusCode::NOT_FOUND,
            Json(err.to_error_response()),
        )),
        Err(err @ BrewMethodServiceError::ValidationError(_)) => Err((
            StatusCode::BAD_REQUEST,
            Json(err.to_error_response()),
        )),
        Err(err) => {
            eprintln!("Failed to retrieve brew method: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to retrieve brew method")),
            ))
        }
    }
}

/// Handler for DELETE /api/brew-methods/:id - Delete a brew method by ID
#[utoipa::path(
    delete,
    path = "/api/brew-methods/{id}",
    tag = "brew-methods",
    params(
        ("id" = String, Path, description = "Brew method ID")
    ),
    responses(
        (status = 204, description = "Brew method deleted successfully"),
        (status = 404, description = "Brew method not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn delete_brew_method(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    match brew_method_service::delete_brew_method(&pool, &id).await {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(err @ BrewMethodServiceError::NotFound(_)) => Err((
            StatusCode::NOT_FOUND,
            Json(err.to_error_response()),
        )),
        Err(err @ BrewMethodServiceError::ValidationError(_)) => Err((
            StatusCode::BAD_REQUEST,
            Json(err.to_error_response()),
        )),
        Err(err) => {
            eprintln!("Failed to delete brew method: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to delete brew method")),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::init_test_db;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        Router,
    };
    use tower::ServiceExt;

    async fn setup_test_app() -> Router {
        let pool = init_test_db().await;
        sqlx::query("DELETE FROM brew_methods")
            .execute(&pool)
            .await
            .expect("Failed to clear brew_methods table for test isolation");

        Router::new()
            .route("/api/brew-methods", axum::routing::post(create_brew_method))
            .route("/api/brew-methods", axum::routing::get(get_brew_methods))
            .route("/api/brew-methods/:id", axum::routing::get(get_brew_method_by_id))
            .route("/api/brew-methods/:id", axum::routing::delete(delete_brew_method))
            .with_state(pool)
    }

    fn create_valid_request_json() -> String {
        serde_json::json!({
            "name": "V60",
            "description": "Pour-over method using Hario V60 dripper"
        })
        .to_string()
    }

    #[tokio::test]
    async fn test_create_brew_method_success() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("POST")
            .uri("/api/brew-methods")
            .header("content-type", "application/json")
            .body(Body::from(create_valid_request_json()))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let brew_method: BrewMethod = serde_json::from_slice(&body).unwrap();

        assert!(!brew_method.id.is_empty());
        assert_eq!(brew_method.name, "V60");
        assert_eq!(brew_method.description, Some("Pour-over method using Hario V60 dripper".to_string()));
    }

    #[tokio::test]
    async fn test_create_brew_method_without_description() {
        let app = setup_test_app().await;

        let request_json = serde_json::json!({
            "name": "Aeropress"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/brew-methods")
            .header("content-type", "application/json")
            .body(Body::from(request_json))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let brew_method: BrewMethod = serde_json::from_slice(&body).unwrap();

        assert_eq!(brew_method.name, "Aeropress");
        assert_eq!(brew_method.description, None);
    }

    #[tokio::test]
    async fn test_create_brew_method_validation_error() {
        let app = setup_test_app().await;

        let invalid_request = serde_json::json!({
            "name": "",
            "description": "Test description"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/brew-methods")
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
    async fn test_get_brew_methods_empty_list() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/brew-methods")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let method_list: BrewMethodListResponse = serde_json::from_slice(&body).unwrap();

        assert_eq!(method_list.brew_methods.len(), 0);
    }

    #[tokio::test]
    async fn test_get_brew_method_by_id_not_found() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/brew-methods/non-existent-id")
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
    async fn test_delete_brew_method_not_found() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("DELETE")
            .uri("/api/brew-methods/non-existent-id")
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
    async fn test_full_crud_cycle_integration() {
        let pool = init_test_db().await;
        sqlx::query("DELETE FROM brew_methods")
            .execute(&pool)
            .await
            .expect("Failed to clear brew_methods table for test isolation");

        let app = Router::new()
            .route("/api/brew-methods", axum::routing::post(create_brew_method))
            .route("/api/brew-methods", axum::routing::get(get_brew_methods))
            .route("/api/brew-methods/:id", axum::routing::get(get_brew_method_by_id))
            .route("/api/brew-methods/:id", axum::routing::delete(delete_brew_method))
            .with_state(pool.clone());

        // CREATE
        let create_request = Request::builder()
            .method("POST")
            .uri("/api/brew-methods")
            .header("content-type", "application/json")
            .body(Body::from(create_valid_request_json()))
            .unwrap();

        let create_response = app.clone().oneshot(create_request).await.unwrap();
        assert_eq!(create_response.status(), StatusCode::CREATED);

        let create_body = axum::body::to_bytes(create_response.into_body(), usize::MAX)
            .await
            .unwrap();
        let created_method: BrewMethod = serde_json::from_slice(&create_body).unwrap();

        // READ (list)
        let list_request = Request::builder()
            .method("GET")
            .uri("/api/brew-methods")
            .body(Body::empty())
            .unwrap();

        let list_response = app.clone().oneshot(list_request).await.unwrap();
        assert_eq!(list_response.status(), StatusCode::OK);

        let list_body = axum::body::to_bytes(list_response.into_body(), usize::MAX)
            .await
            .unwrap();
        let method_list: BrewMethodListResponse = serde_json::from_slice(&list_body).unwrap();
        assert_eq!(method_list.brew_methods.len(), 1);

        // READ (by ID)
        let get_request = Request::builder()
            .method("GET")
            .uri(&format!("/api/brew-methods/{}", created_method.id))
            .body(Body::empty())
            .unwrap();

        let get_response = app.clone().oneshot(get_request).await.unwrap();
        assert_eq!(get_response.status(), StatusCode::OK);

        // DELETE
        let delete_request = Request::builder()
            .method("DELETE")
            .uri(&format!("/api/brew-methods/{}", created_method.id))
            .body(Body::empty())
            .unwrap();

        let delete_response = app.clone().oneshot(delete_request).await.unwrap();
        assert_eq!(delete_response.status(), StatusCode::NO_CONTENT);

        // Verify deletion
        let verify_request = Request::builder()
            .method("GET")
            .uri(&format!("/api/brew-methods/{}", created_method.id))
            .body(Body::empty())
            .unwrap();

        let verify_response = app.oneshot(verify_request).await.unwrap();
        assert_eq!(verify_response.status(), StatusCode::NOT_FOUND);
    }
}
