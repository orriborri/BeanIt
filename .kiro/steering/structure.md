# Project Structure

## Repository Layout

```
.
├── .kiro/                    # Kiro IDE configuration
│   ├── specs/               # Feature specifications
│   └── steering/            # AI assistant steering rules
├── backend/                 # Rust backend application
│   ├── migrations/          # SQLx database migrations
│   ├── src/
│   │   ├── handlers/        # HTTP request handlers (Axum routes)
│   │   ├── models/          # Data models and types
│   │   ├── repository/      # Database access layer (SQLx)
│   │   ├── services/        # Business logic layer
│   │   ├── lib.rs          # Library exports
│   │   └── main.rs         # Application entry point
│   ├── Cargo.toml          # Rust dependencies
│   └── coffee_brewing.db   # SQLite database file
├── shell.nix               # Nix development environment
└── README.md               # Project documentation
```

## Backend Architecture

The Rust backend follows a layered architecture:

1. **Handlers** (`src/handlers/`): HTTP request/response handling with Axum
2. **Services** (`src/services/`): Business logic and validation
3. **Repository** (`src/repository/`): Database operations with SQLx
4. **Models** (`src/models/`): Shared data structures

## Module Organization

- Each layer has a `mod.rs` file that exports public interfaces
- `lib.rs` re-exports all modules for library usage
- `main.rs` contains server initialization and routing
- Tests are co-located with implementation using `#[cfg(test)]`

## Database

- Migrations use SQLx format: `YYYYMMDD_description.sql`
- Migration runner is in `repository/mod.rs::init_db()`
- Database is created automatically if it doesn't exist

## Configuration

- Server runs on `127.0.0.1:3001`
- CORS is configured to allow all origins (development mode)
- Database URL: `sqlite:./coffee_brewing.db`
