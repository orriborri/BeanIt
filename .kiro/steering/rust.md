---
inclusion: fileMatch
fileMatchPattern: ['**/*.rs', '**/Cargo.toml']
---

# Rust Backend Guidelines

## Architecture

Layered architecture with clear separation:
- **Handlers** (`src/handlers/`): HTTP request/response with Axum routes
- **Services** (`src/services/`): Business logic and validation
- **Repository** (`src/repository/`): Database operations with SQLx
- **Models** (`src/models/`): Shared data structures
- **OpenAPI** (`src/openapi.rs`): API documentation configuration

Each layer exports public interfaces via `mod.rs`, re-exported through `lib.rs`.

## Code Style

- Follow Rust 2021 edition idioms
- Treat all Clippy warnings as errors
- Use `cargo fmt` for consistent formatting
- Naming: `snake_case` for functions/variables/modules, `PascalCase` for types/structs/enums
- Prefer `&str` over `String` for function parameters
- Use explicit error types over generic errors
- Prefer explicit error handling over panics in production code
- Use pattern matching for clarity when destructuring

## Async Patterns

- Use `#[tokio::main]` for entry point, `#[tokio::test]` for async tests
- Prefer `async/await` over manual futures
- Use `tokio::spawn` for concurrent tasks
- Always handle `JoinHandle` results

## Database (SQLx)

- Use compile-time checked queries with `sqlx::query!` macro when possible
- Share `SqlitePool` via Axum application state
- Migrations: `migrations/YYYYMMDD_description.sql` format
- Run migrations automatically on startup via `sqlx::migrate!`
- For tests: use `sqlite::memory:` (real database, not mocks) and close pools with `pool.close().await`
- Return `Result<T, sqlx::Error>` for database operations

## Error Handling

- Use `?` operator for error propagation
- Map errors to appropriate HTTP status codes in handlers
- Provide meaningful error messages for API responses
- Use `expect()` only in tests or initialization code

## Axum Web Framework

- Router composition with `Router::new()`
- Extract state with `State<T>`, JSON with `Json<T>`
- Return responses with `Json<T>` or status codes
- Use `tower-http` middleware (CORS, tracing)
- Server binding: `127.0.0.1:3001`

## OpenAPI Documentation

- Add `utoipa::ToSchema` derive to all API models
- Add `#[utoipa::path(...)]` annotations to all handlers
- Document request/response types and status codes
- Use `#[schema(example = "...")]` for better documentation
- Register all paths and schemas in `src/openapi.rs`
- OpenAPI spec served at `/api/openapi.json`

## Serialization

- Derive `Serialize` and `Deserialize` for API types
- Use `#[serde(rename_all = "camelCase")]` for JSON compatibility with frontend
- Use `chrono::DateTime<Utc>` for timestamps
- Use `uuid::Uuid` (v4) for IDs

## Testing

Priority order:
1. **Spec tests (E2E)**: Test through HTTP endpoints - highest priority
2. **Unit tests**: Only for business logic (validation, calculations, transformations)
3. **Integration tests**: For CRUD operations without logic

Patterns:
- Co-locate tests with implementation using `#[cfg(test)]` modules
- Use `sqlite::memory:` for database tests (real dependencies, not mocks)
- Test CRUD cycle: create → read → update → delete
- Test validation rules, boundary conditions, and error cases
- Descriptive naming: `test_create_brew_session_validates_temperature`

## Dependencies

- `axum` 0.7 - Web framework
- `tokio` 1.x - Async runtime
- `sqlx` 0.7 - Database (features: runtime-tokio-rustls, sqlite)
- `serde` + `serde_json` - Serialization
- `uuid` - ID generation (features: v4, serde)
- `chrono` - Timestamps (feature: serde)
- `tower-http` - Middleware (feature: cors)
- `utoipa` - OpenAPI spec generation (features: axum_extras, chrono, uuid)