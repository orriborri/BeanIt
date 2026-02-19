---
inclusion: always
---

# Project Structure

## Architectural Principles

- Use vertically integrated domain-driven development
- Components should rarely reference siblings or children
- Shared code belongs in common folders
- Each domain owns its complete vertical slice (handlers → services → repository)

## Repository Layout

```
.
├── .kiro/                    # Kiro IDE configuration
│   ├── specs/               # Feature specifications
│   └── steering/            # AI assistant steering rules
├── backend/                 # Rust backend (Axum + SQLx)
│   ├── migrations/          # SQLx database migrations (YYYYMMDD_description.sql)
│   ├── src/
│   │   ├── handlers/        # HTTP layer: request/response handling (Axum routes)
│   │   ├── services/        # Business layer: validation and logic
│   │   ├── repository/      # Data layer: database operations (SQLx)
│   │   ├── models/          # Shared data structures and types
│   │   ├── lib.rs          # Library exports for all modules
│   │   └── main.rs         # Application entry point and server setup
│   ├── tests/              # Integration tests
│   ├── types/              # TypeScript type definitions (generated)
│   ├── Cargo.toml          # Rust dependencies
│   └── coffee_brewing.db   # SQLite database file
├── frontend/               # Next.js 14 frontend (App Router)
│   ├── app/                # Next.js app directory
│   └── types/              # TypeScript types
├── types/                  # Shared TypeScript types
├── shell.nix               # Nix development environment
└── README.md               # Project documentation
```

## Backend Architecture

The backend follows a strict three-layer architecture with clear separation of concerns:

### Layer Responsibilities

1. **Handlers** (`src/handlers/`): HTTP request/response handling
   - Parse and validate HTTP requests
   - Call service layer functions
   - Format responses (JSON serialization)
   - Handle HTTP-specific concerns (status codes, headers)
   - NO business logic or database access

2. **Services** (`src/services/`): Business logic and validation
   - Validate business rules (temperature ranges, required fields)
   - Orchestrate repository calls
   - Transform data between layers
   - Handle domain-specific errors
   - NO HTTP concerns or direct database access

3. **Repository** (`src/repository/`): Database operations
   - Execute SQL queries via SQLx
   - Map database rows to Rust structs
   - Handle database-specific errors
   - NO validation or business logic

4. **Models** (`src/models/`): Shared data structures
   - Define request/response types
   - Define database entity types
   - Implement serialization/deserialization

### Data Flow

```
HTTP Request → Handler → Service → Repository → Database
                  ↓         ↓          ↓
            Validation  Business   SQL Query
                       Logic
```

### Layer Communication Rules

- Handlers call services only (never repositories directly)
- Services call repositories only
- Repositories interact with database only
- Models are shared across all layers
- Each layer returns `Result<T, E>` for error handling

## Module Organization

### File Structure Conventions

- Each domain has its own module file in each layer (e.g., `brew_handlers.rs`, `brew_service.rs`, `brew_repository.rs`)
- Each layer directory has a `mod.rs` that exports public interfaces
- `lib.rs` re-exports all modules for library usage
- `main.rs` contains server initialization, routing, and startup logic

### Naming Conventions

- Files: `snake_case.rs` (e.g., `brew_method_handlers.rs`)
- Modules: `snake_case` (e.g., `mod brew_handlers;`)
- Functions: `snake_case` (e.g., `create_brew_session`)
- Types: `PascalCase` (e.g., `BrewSession`, `CreateBrewRequest`)

### Test Organization

- Tests are co-located with implementation using `#[cfg(test)]` modules
- Integration tests go in `backend/tests/`
- Test functions use descriptive names: `test_<action>_<scenario>_<expected_result>`
- Example: `test_create_brew_session_validates_temperature_range`

## Database

### Migration Management

- Migrations use SQLx format: `YYYYMMDD_description.sql`
- Stored in `backend/migrations/`
- Migration runner is in `repository/mod.rs::init_db()`
- Migrations run automatically on server startup
- Database file is created automatically if it doesn't exist

### Database Access

- Use SQLx with compile-time checked queries
- All queries are parameterized (no string concatenation)
- Connection pool is passed to repository functions
- Database URL: `sqlite:./coffee_brewing.db`

## Configuration

### Server Settings

- Host: `127.0.0.1`
- Port: `3001`
- CORS: Configured to allow all origins (development mode only)
- Database: SQLite at `./coffee_brewing.db`

### Environment

- Development environment managed by Nix shell
- Database URL is auto-configured in Nix shell
- All dependencies specified in `shell.nix`

## Adding New Features

When adding a new feature domain (e.g., "ratings"):

1. Create migration: `backend/migrations/YYYYMMDD_create_ratings.sql`
2. Add model: `backend/src/models/rating.rs` and export in `models/mod.rs`
   - Add `utoipa::ToSchema` derive for OpenAPI
   - Add schema annotations for documentation
3. Add repository: `backend/src/repository/rating_repository.rs` and export in `repository/mod.rs`
4. Add service: `backend/src/services/rating_service.rs` and export in `services/mod.rs`
5. Add handlers: `backend/src/handlers/rating_handlers.rs` and export in `handlers/mod.rs`
   - Add `#[utoipa::path(...)]` annotations
6. Register routes in `main.rs`
7. Register paths and schemas in `backend/src/openapi.rs`
8. Add tests in each layer using `#[cfg(test)]` modules
9. Regenerate TypeScript types: `node generate-api.js`
