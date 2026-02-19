# Coffee Brewing Tracker

A full-stack application for tracking coffee brewing sessions, built with Next.js, Rust, and SQLite.

## Development Environment Setup

This project uses Nix shell for a reproducible development environment.

### Prerequisites

- [Nix package manager](https://nixos.org/download.html) installed on your system

### Entering the Development Environment

To enter the Nix shell with all required dependencies:

```bash
nix-shell
```

This will provide:
- Node.js v20.x for Next.js development
- Rust toolchain (rustc, cargo, rustfmt, clippy)
- Playwright and browser binaries for E2E testing
- SQLite database
- Development utilities (git, curl, pkg-config, openssl)

### Environment Variables

The Nix shell automatically sets:
- `PLAYWRIGHT_BROWSERS_PATH`: Path to Playwright browser binaries
- `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD`: Prevents redundant browser downloads
- `DATABASE_URL`: SQLite database connection string

### Project Structure

```
.
├── .kiro/                    # Kiro IDE configuration and steering rules
├── backend/                 # Rust backend (Axum + SQLite)
│   ├── src/
│   │   ├── handlers/        # HTTP request/response handling
│   │   ├── services/        # Business logic and validation
│   │   ├── repository/      # Database operations
│   │   ├── models/          # Data structures with OpenAPI schemas
│   │   ├── openapi.rs       # OpenAPI documentation config
│   │   ├── lib.rs           # Library exports
│   │   └── main.rs          # Server entry point
│   ├── migrations/          # Database migrations
│   ├── openapi.json         # Generated OpenAPI spec
│   └── tests/               # Integration tests
├── frontend/                # Next.js 14 frontend
│   ├── app/                 # App Router pages
│   ├── lib/
│   │   └── api-client.ts    # Type-safe API client
│   └── types/
│       └── api.ts           # Generated TypeScript types
├── generate-api.js          # OpenAPI type generation script
├── moon.yml                 # Moon task configuration
├── shell.nix                # Nix development environment
└── README.md                # This file
```

## Backend API

The Rust backend provides a fully type-safe REST API with OpenAPI documentation.

### API Endpoints

#### Brew Sessions
- `POST /api/brews` - Create a new brew session
- `GET /api/brews` - List brew sessions (paginated)
- `GET /api/brews/:id` - Get a specific brew session

#### Grinders
- `POST /api/grinders` - Create a new grinder
- `GET /api/grinders` - List all grinders
- `GET /api/grinders/:id` - Get a specific grinder
- `DELETE /api/grinders/:id` - Delete a grinder

#### Brew Methods
- `POST /api/brew-methods` - Create a new brew method
- `GET /api/brew-methods` - List all brew methods
- `GET /api/brew-methods/:id` - Get a specific brew method
- `DELETE /api/brew-methods/:id` - Delete a brew method

#### Coffee Beans
- `POST /api/coffee-beans` - Create a new coffee bean
- `GET /api/coffee-beans` - List all coffee beans
- `GET /api/coffee-beans/:id` - Get a specific coffee bean
- `DELETE /api/coffee-beans/:id` - Delete a coffee bean

## Development Workflow

### Using Moon (Recommended)

```bash
# Enter Nix shell
nix-shell

# Generate TypeScript types from OpenAPI spec
moon run BeanIt:generate-api

# Start backend server
moon run backend:dev

# Start frontend dev server
moon run frontend:dev

# Run backend tests
moon run backend:test

# Start both backend and frontend
moon run BeanIt:dev

# Full dev mode: backend watch + auto type generation + frontend hot reload
moon run BeanIt:dev-full
```

**Recommended**: Use `moon run BeanIt:dev-full` for active development - it automatically:
- Watches backend for changes (requires `cargo install cargo-watch`)
- Rebuilds backend on save
- Regenerates TypeScript types
- Hot reloads frontend with new types

### CI Pipeline

When backend files change, `moon ci` automatically runs:

```
backend:build → backend:generate-openapi → frontend:generate-types → frontend:build
```

This ensures TypeScript types are always in sync with the backend API.

### Manual Commands

```bash
# Enter Nix shell
nix-shell

# Generate TypeScript types
node generate-api.js

# Start backend
cd backend && cargo run

# Start frontend
cd frontend && npm install && npm run dev

# Run tests
cd backend && cargo test
```

## API Documentation

- OpenAPI spec: http://127.0.0.1:3001/api/openapi.json
- Use tools like Swagger Editor or Postman for interactive exploration

## TypeScript Types

All API types are automatically generated from the OpenAPI spec using `openapi-typescript`. The type-safe API client is available at `frontend/lib/api-client.ts`.

```typescript
import { api } from '@/lib/api-client';

// Fully typed API calls
const { data, error } = await api.GET('/api/grinders');
```

After backend changes, regenerate types:
```bash
moon run api:generate
# or
node generate-api.js
```

## Next Steps

- Build responsive Next.js frontend UI
- Add Playwright E2E tests

## Requirements

All features are implemented! See `.kiro/steering/features.md` for the complete feature list.

The application includes:
- Full REST API backend with Rust/Axum
- Responsive Next.js frontend
- TypeScript type safety throughout
- Mobile, tablet, and desktop support
