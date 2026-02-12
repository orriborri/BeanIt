// Integration tests for the Coffee Brewing Tracker API
// Tests complete HTTP request/response cycles with real database

use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use coffee_brewing_backend::{
    domains::brews::handlers as brew_handlers,
    models::{BrewListResponse, BrewSession, ErrorResponse},
    repository::init_db,
};
use serde_json;
use sqlx::SqlitePool;
use tower::ServiceExt;

/// Sets up a test router with the given pool
fn setup_router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/api/brews", axum::routing::post(brew_handlers::create_brew))
        .route("/api/brews", axum::routing::get(brew_handlers::get_brews))
        .route(
            "/api/brews/:id",
            axum::routing::get(brew_handlers::get_brew_by_id),
        )
        .with_state(pool)
}

/// Creates a valid brew request JSON payload
fn create_valid_brew_json() -> String {
    serde_json::json!({
        "brewMethod": "Pour Over",
        "coffeeOrigin": "Ethiopia",
        "grinderUsed": "Comandante",
        "grindSize": "Medium-Fine",
        "grindRange": "15",
        "waterTemperature": 93.0,
        "brewTime": 180,
        "tastingNotes": "Floral notes with citrus finish"
    })
    .to_string()
}

/// Creates a brew request with custom values
fn create_custom_brew_json(method: &str, origin: &str, temperature: f32, time: i32) -> String {
    serde_json::json!({
        "brewMethod": method,
        "coffeeOrigin": origin,
        "grinderUsed": "Comandante",
        "grindSize": "Medium-Fine",
        "grindRange": "15",
        "waterTemperature": temperature,
        "brewTime": time,
        "tastingNotes": "Test notes"
    })
    .to_string()
}

/// Helper to extract response body as bytes
async fn get_response_body(response: axum::response::Response) -> Vec<u8> {
    axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec()
}

#[tokio::test]
async fn test_create_brew_session_success() {
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = setup_router(pool);

    let request = Request::builder()
        .method("POST")
        .uri("/api/brews")
        .header("content-type", "application/json")
        .body(Body::from(create_valid_brew_json()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    let body = get_response_body(response).await;
    let brew_session: BrewSession = serde_json::from_slice(&body).unwrap();

    assert!(!brew_session.id.is_empty());
    assert_eq!(brew_session.brew_method, "Pour Over");
    assert_eq!(brew_session.coffee_origin, "Ethiopia");
    assert_eq!(brew_session.water_temperature, 93.0);
    assert_eq!(brew_session.brew_time, 180);
}

#[tokio::test]
async fn test_create_brew_session_validation_errors() {
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = setup_router(pool);

    let invalid_json = serde_json::json!({
        "brewMethod": "",
        "coffeeOrigin": "Ethiopia",
        "grinderUsed": "",
        "grindSize": "Medium-Fine",
        "grindRange": "",
        "waterTemperature": 150.0,
        "brewTime": -10,
        "tastingNotes": "Test"
    })
    .to_string();

    let request = Request::builder()
        .method("POST")
        .uri("/api/brews")
        .header("content-type", "application/json")
        .body(Body::from(invalid_json))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body = get_response_body(response).await;
    let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();

    assert!(error_response.error.contains("Validation failed"));
}

#[tokio::test]
async fn test_get_brews_empty_list() {
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = setup_router(pool);

    let request = Request::builder()
        .method("GET")
        .uri("/api/brews")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = get_response_body(response).await;
    let brew_list: BrewListResponse = serde_json::from_slice(&body).unwrap();

    assert_eq!(brew_list.brews.len(), 0);
    assert_eq!(brew_list.total, 0);
    assert_eq!(brew_list.page, 1);
    assert_eq!(brew_list.limit, 20);
}

#[tokio::test]
async fn test_get_brews_with_data() {
    let pool = init_db("sqlite::memory:").await.unwrap();

    // Create multiple brew sessions
    for i in 0..5 {
        let app = setup_router(pool.clone());
        let brew_json = create_custom_brew_json(
            &format!("Method {}", i),
            &format!("Origin {}", i),
            90.0 + i as f32,
            180 + i * 10,
        );

        let create_request = Request::builder()
            .method("POST")
            .uri("/api/brews")
            .header("content-type", "application/json")
            .body(Body::from(brew_json))
            .unwrap();

        let create_response = app.oneshot(create_request).await.unwrap();
        assert_eq!(create_response.status(), StatusCode::CREATED);
    }

    // Get the list
    let app = setup_router(pool);
    let get_request = Request::builder()
        .method("GET")
        .uri("/api/brews")
        .body(Body::empty())
        .unwrap();

    let get_response = app.oneshot(get_request).await.unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);

    let body = get_response_body(get_response).await;
    let brew_list: BrewListResponse = serde_json::from_slice(&body).unwrap();

    assert_eq!(brew_list.brews.len(), 5);
    assert_eq!(brew_list.total, 5);
}

#[tokio::test]
async fn test_get_brews_invalid_pagination() {
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = setup_router(pool);

    let request = Request::builder()
        .method("GET")
        .uri("/api/brews?page=0")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body = get_response_body(response).await;
    let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();
    assert!(error_response.error.contains("Invalid pagination"));
}

#[tokio::test]
async fn test_get_brew_by_id_success() {
    let pool = init_db("sqlite::memory:").await.unwrap();

    // Create a brew session
    let app = setup_router(pool.clone());
    let create_request = Request::builder()
        .method("POST")
        .uri("/api/brews")
        .header("content-type", "application/json")
        .body(Body::from(create_valid_brew_json()))
        .unwrap();

    let create_response = app.oneshot(create_request).await.unwrap();
    let create_body = get_response_body(create_response).await;
    let created_brew: BrewSession = serde_json::from_slice(&create_body).unwrap();

    // Retrieve it by ID
    let app = setup_router(pool);
    let get_request = Request::builder()
        .method("GET")
        .uri(&format!("/api/brews/{}", created_brew.id))
        .body(Body::empty())
        .unwrap();

    let get_response = app.oneshot(get_request).await.unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);

    let get_body = get_response_body(get_response).await;
    let retrieved_brew: BrewSession = serde_json::from_slice(&get_body).unwrap();

    assert_eq!(retrieved_brew.id, created_brew.id);
    assert_eq!(retrieved_brew.brew_method, created_brew.brew_method);
}

#[tokio::test]
async fn test_get_brew_by_id_not_found() {
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = setup_router(pool);

    let request = Request::builder()
        .method("GET")
        .uri("/api/brews/non-existent-id")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body = get_response_body(response).await;
    let error_response: ErrorResponse = serde_json::from_slice(&body).unwrap();
    assert!(error_response.error.contains("not found"));
}
