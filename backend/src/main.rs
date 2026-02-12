mod domains;
mod models;
mod repository;
mod openapi;

use axum::{routing::{get, post}, Router};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use utoipa::OpenApi;

use domains::brews::handlers as brew_handlers;
use domains::brew_methods::handlers as brew_method_handlers;
use domains::coffee_beans::handlers as coffee_bean_handlers;
use domains::grinders::handlers as grinder_handlers;
use openapi::ApiDoc;

#[tokio::main]
async fn main() {
    // Database URL - using SQLite file in current directory
    let database_url = "sqlite:./coffee_brewing.db";

    // Initialize database and run migrations
    let pool = repository::init_db(database_url)
        .await
        .expect("Failed to initialize database");

    println!("Database initialized successfully");

    // Configure CORS middleware for frontend requests
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build application routes
    let app = Router::new()
        .route("/", get(health_check))
        // API routes for brew sessions
        .route("/api/brews", post(brew_handlers::create_brew))
        .route("/api/brews", get(brew_handlers::get_brews))
        .route("/api/brews/templates", get(brew_handlers::get_brew_templates))
        .route("/api/brews/:id", get(brew_handlers::get_brew_by_id))
        // API routes for grinders
        .route("/api/grinders", post(grinder_handlers::create_grinder))
        .route("/api/grinders", get(grinder_handlers::get_grinders))
        .route("/api/grinders/:id", get(grinder_handlers::get_grinder_by_id))
        .route("/api/grinders/:id", axum::routing::delete(grinder_handlers::delete_grinder))
        // API routes for brew methods
        .route("/api/brew-methods", post(brew_method_handlers::create_brew_method))
        .route("/api/brew-methods", get(brew_method_handlers::get_brew_methods))
        .route("/api/brew-methods/:id", get(brew_method_handlers::get_brew_method_by_id))
        .route("/api/brew-methods/:id", axum::routing::delete(brew_method_handlers::delete_brew_method))
        // API routes for coffee beans
        .route("/api/coffee-beans", post(coffee_bean_handlers::create_coffee_bean))
        .route("/api/coffee-beans", get(coffee_bean_handlers::get_coffee_beans))
        .route("/api/coffee-beans/:id", get(coffee_bean_handlers::get_coffee_bean_by_id))
        .route("/api/coffee-beans/:id", axum::routing::delete(coffee_bean_handlers::delete_coffee_bean))
        // OpenAPI spec endpoint
        .route("/api/openapi.json", get(serve_openapi_spec))
        .with_state(pool)
        .layer(cors);

    // Start server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3001));
    println!("Server running on http://{}", addr);
    println!("OpenAPI spec: http://{}/api/openapi.json", addr);
    println!("\nAPI endpoints:");
    println!("  POST /api/brews - Create new brew session");
    println!("  GET  /api/brews - Get paginated brew sessions");
    println!("  GET  /api/brews/templates - Get brew templates");
    println!("  GET  /api/brews/:id - Get specific brew session");
    println!("  POST /api/grinders - Create new grinder");
    println!("  GET  /api/grinders - Get all grinders");
    println!("  GET  /api/grinders/:id - Get specific grinder");
    println!("  DELETE /api/grinders/:id - Delete grinder");
    println!("  POST /api/brew-methods - Create new brew method");
    println!("  GET  /api/brew-methods - Get all brew methods");
    println!("  GET  /api/brew-methods/:id - Get specific brew method");
    println!("  DELETE /api/brew-methods/:id - Delete brew method");
    println!("  POST /api/coffee-beans - Create new coffee bean");
    println!("  GET  /api/coffee-beans - Get all coffee beans");
    println!("  GET  /api/coffee-beans/:id - Get specific coffee bean");
    println!("  DELETE /api/coffee-beans/:id - Delete coffee bean");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "Coffee Brewing Tracker API is running"
}

async fn serve_openapi_spec() -> axum::Json<utoipa::openapi::OpenApi> {
    axum::Json(ApiDoc::openapi())
}
