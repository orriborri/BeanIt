// HTTP handlers for grinder endpoints

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use sqlx::SqlitePool;

use crate::models::{Grinder, CreateGrinderRequest, GrinderListResponse, ErrorResponse};
use super::service::{self as grinder_service, GrinderServiceError};

/// Handler for POST /api/grinders - Create a new grinder
#[utoipa::path(
    post,
    path = "/api/grinders",
    tag = "grinders",
    request_body = CreateGrinderRequest,
    responses(
        (status = 201, description = "Grinder created successfully", body = Grinder),
        (status = 400, description = "Validation error", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_grinder(
    State(pool): State<SqlitePool>,
    Json(request): Json<CreateGrinderRequest>,
) -> Result<(StatusCode, Json<Grinder>), (StatusCode, Json<ErrorResponse>)> {
    match grinder_service::create_grinder(&pool, request).await {
        Ok(grinder) => Ok((StatusCode::CREATED, Json(grinder))),
        Err(err @ GrinderServiceError::ValidationError(_)) => {
            Err((StatusCode::BAD_REQUEST, Json(err.to_error_response())))
        }
        Err(err) => {
            eprintln!("Failed to create grinder: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to create grinder")),
            ))
        }
    }
}

/// Handler for GET /api/grinders - Get all grinders
#[utoipa::path(
    get,
    path = "/api/grinders",
    tag = "grinders",
    responses(
        (status = 200, description = "List of grinders", body = GrinderListResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_grinders(
    State(pool): State<SqlitePool>,
) -> Result<Json<GrinderListResponse>, (StatusCode, Json<ErrorResponse>)> {
    match grinder_service::get_grinders(&pool).await {
        Ok(response) => Ok(Json(response)),
        Err(err) => {
            eprintln!("Failed to retrieve grinders: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to retrieve grinders")),
            ))
        }
    }
}

/// Handler for GET /api/grinders/:id - Get a specific grinder by ID
#[utoipa::path(
    get,
    path = "/api/grinders/{id}",
    tag = "grinders",
    params(
        ("id" = String, Path, description = "Grinder ID")
    ),
    responses(
        (status = 200, description = "Grinder found", body = Grinder),
        (status = 404, description = "Grinder not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_grinder_by_id(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<Json<Grinder>, (StatusCode, Json<ErrorResponse>)> {
    match grinder_service::get_grinder_by_id(&pool, &id).await {
        Ok(grinder) => Ok(Json(grinder)),
        Err(err @ GrinderServiceError::NotFound(_)) => Err((
            StatusCode::NOT_FOUND,
            Json(err.to_error_response()),
        )),
        Err(err @ GrinderServiceError::ValidationError(_)) => Err((
            StatusCode::BAD_REQUEST,
            Json(err.to_error_response()),
        )),
        Err(err) => {
            eprintln!("Failed to retrieve grinder: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to retrieve grinder")),
            ))
        }
    }
}

/// Handler for DELETE /api/grinders/:id - Delete a grinder by ID
#[utoipa::path(
    delete,
    path = "/api/grinders/{id}",
    tag = "grinders",
    params(
        ("id" = String, Path, description = "Grinder ID")
    ),
    responses(
        (status = 204, description = "Grinder deleted successfully"),
        (status = 404, description = "Grinder not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn delete_grinder(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    match grinder_service::delete_grinder(&pool, &id).await {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(err @ GrinderServiceError::NotFound(_)) => Err((
            StatusCode::NOT_FOUND,
            Json(err.to_error_response()),
        )),
        Err(err @ GrinderServiceError::ValidationError(_)) => Err((
            StatusCode::BAD_REQUEST,
            Json(err.to_error_response()),
        )),
        Err(err) => {
            eprintln!("Failed to delete grinder: {}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new("Failed to delete grinder")),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::{init_db, init_test_db};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        Router,
    };
    use tower::ServiceExt;

    async fn setup_test_app() -> Router {
        let pool = init_test_db().await;

        Router::new()
            .route("/api/grinders", axum::routing::post(create_grinder))
            .route("/api/grinders", axum::routing::get(get_grinders))
            .route("/api/grinders/:id", axum::routing::get(get_grinder_by_id))
            .route("/api/grinders/:id", axum::routing::delete(delete_grinder))
            .with_state(pool)
    }

    fn create_valid_request_json() -> String {
        serde_json::json!({
            "name": "C40 MK4",
            "brand": "Comandante",
            "grinderType": "Manual"
        })
        .to_string()
    }

    #[tokio::test]
    async fn test_create_grinder_success() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("POST")
            .uri("/api/grinders")
            .header("content-type", "application/json")
            .body(Body::from(create_valid_request_json()))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let grinder: Grinder = serde_json::from_slice(&body).unwrap();

        assert!(!grinder.id.is_empty());
        assert_eq!(grinder.name, "C40 MK4");
        assert_eq!(grinder.brand, "Comandante");
        assert_eq!(grinder.grinder_type, "Manual");
    }

    #[tokio::test]
    async fn test_create_grinder_validation_error() {
        let app = setup_test_app().await;

        let invalid_request = serde_json::json!({
            "name": "",
            "brand": "Comandante",
            "grinderType": "Invalid"
        })
        .to_string();

        let request = Request::builder()
            .method("POST")
            .uri("/api/grinders")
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
    async fn test_get_grinders_empty_list() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/grinders")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let grinder_list: GrinderListResponse = serde_json::from_slice(&body).unwrap();

        assert_eq!(grinder_list.grinders.len(), 0);
    }

    #[tokio::test]
    async fn test_get_grinder_by_id_not_found() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("GET")
            .uri("/api/grinders/non-existent-id")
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
    async fn test_delete_grinder_not_found() {
        let app = setup_test_app().await;

        let request = Request::builder()
            .method("DELETE")
            .uri("/api/grinders/non-existent-id")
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
    async fn test_create_and_retrieve_grinder_integration() {
        let pool = init_test_db().await;

        // Create a grinder using the service directly
        let request = CreateGrinderRequest {
            name: "Encore".to_string(),
            brand: "Baratza".to_string(),
            grinder_type: "Electric".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };

        let created_grinder = crate::domains::grinders::service::create_grinder(&pool, request)
            .await
            .unwrap();

        // Test the get_grinder_by_id handler
        let app = Router::new()
            .route("/api/grinders/:id", axum::routing::get(get_grinder_by_id))
            .with_state(pool);

        let get_request = Request::builder()
            .method("GET")
            .uri(&format!("/api/grinders/{}", created_grinder.id))
            .body(Body::empty())
            .unwrap();

        let get_response = app.oneshot(get_request).await.unwrap();
        assert_eq!(get_response.status(), StatusCode::OK);

        let get_body = axum::body::to_bytes(get_response.into_body(), usize::MAX)
            .await
            .unwrap();
        let retrieved_grinder: Grinder = serde_json::from_slice(&get_body).unwrap();

        assert_eq!(retrieved_grinder.id, created_grinder.id);
        assert_eq!(retrieved_grinder.name, created_grinder.name);
        assert_eq!(retrieved_grinder.grinder_type, "Electric");
    }

    #[tokio::test]
    async fn test_full_crud_cycle_integration() {
        let pool = init_test_db().await;

        // CREATE
        let app = Router::new()
            .route("/api/grinders", axum::routing::post(create_grinder))
            .route("/api/grinders", axum::routing::get(get_grinders))
            .route("/api/grinders/:id", axum::routing::get(get_grinder_by_id))
            .route("/api/grinders/:id", axum::routing::delete(delete_grinder))
            .with_state(pool.clone());

        let create_request = Request::builder()
            .method("POST")
            .uri("/api/grinders")
            .header("content-type", "application/json")
            .body(Body::from(create_valid_request_json()))
            .unwrap();

        let create_response = app.clone().oneshot(create_request).await.unwrap();
        assert_eq!(create_response.status(), StatusCode::CREATED);

        let create_body = axum::body::to_bytes(create_response.into_body(), usize::MAX)
            .await
            .unwrap();
        let created_grinder: Grinder = serde_json::from_slice(&create_body).unwrap();

        // READ (list)
        let list_request = Request::builder()
            .method("GET")
            .uri("/api/grinders")
            .body(Body::empty())
            .unwrap();

        let list_response = app.clone().oneshot(list_request).await.unwrap();
        assert_eq!(list_response.status(), StatusCode::OK);

        let list_body = axum::body::to_bytes(list_response.into_body(), usize::MAX)
            .await
            .unwrap();
        let grinder_list: GrinderListResponse = serde_json::from_slice(&list_body).unwrap();
        assert_eq!(grinder_list.grinders.len(), 1);

        // READ (by ID)
        let get_request = Request::builder()
            .method("GET")
            .uri(&format!("/api/grinders/{}", created_grinder.id))
            .body(Body::empty())
            .unwrap();

        let get_response = app.clone().oneshot(get_request).await.unwrap();
        assert_eq!(get_response.status(), StatusCode::OK);

        // DELETE
        let delete_request = Request::builder()
            .method("DELETE")
            .uri(&format!("/api/grinders/{}", created_grinder.id))
            .body(Body::empty())
            .unwrap();

        let delete_response = app.clone().oneshot(delete_request).await.unwrap();
        assert_eq!(delete_response.status(), StatusCode::NO_CONTENT);

        // Verify deletion
        let verify_request = Request::builder()
            .method("GET")
            .uri(&format!("/api/grinders/{}", created_grinder.id))
            .body(Body::empty())
            .unwrap();

        let verify_response = app.oneshot(verify_request).await.unwrap();
        assert_eq!(verify_response.status(), StatusCode::NOT_FOUND);
    }
}
