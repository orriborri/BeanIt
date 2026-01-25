# Technology Stack

## Backend

- **Language**: Rust (edition 2021)
- **Web Framework**: Axum 0.7 (async, built on Tokio)
- **Database**: SQLite with SQLx 0.7 (runtime-tokio-rustls)
- **Key Libraries**:
  - `serde` + `serde_json` for serialization
  - `uuid` (v4) for ID generation
  - `chrono` for timestamps
  - `tower-http` for CORS middleware

## Frontend

- **Framework**: Next.js 14 (App Router)
- **Language**: TypeScript
- **Styling**: Tailwind CSS
- **Testing**: Playwright for E2E tests

## Development Environment

- **Package Manager**: Nix shell for reproducible environments
- **Node.js**: v20.x
- **Rust Toolchain**: stable (rustc, cargo, rustfmt, clippy)

## Common Commands

### Backend (from `backend/` directory)

```bash
# Build the project
cargo build

# Run the backend server (port 3001)
cargo run

# Run tests
cargo test

# Format code
cargo fmt

# Lint code
cargo clippy

# Check without building
cargo check
```

### Development Environment

```bash
# Enter Nix shell with all dependencies
nix-shell

# Database URL is auto-set in Nix shell
# Backend uses: sqlite:./coffee_brewing.db
```

### Database

- Migrations are in `backend/migrations/`
- SQLx runs migrations automatically on startup
- Database file: `backend/coffee_brewing.db`
