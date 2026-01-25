# Design Document

## Overview

The Coffee Brewing Tracker is a full-stack application consisting of a Next.js frontend, a Rust backend API, and Playwright for end-to-end testing. The system uses a Nix shell for reproducible development environments. The architecture follows a client-server model with RESTful API communication between the frontend and backend.

## Architecture

```mermaid
graph TB
    subgraph "Frontend (Next.js)"
        UI[User Interface]
        API_CLIENT[API Client]
        PAGES[Pages/Routes]
    end
    
    subgraph "Backend (Rust)"
        API[REST API - Axum]
        HANDLERS[Request Handlers]
        SERVICES[Business Logic]
        REPO[Repository Layer]
        DB[(SQLite Database)]
    end
    
    subgraph "Testing"
        E2E[Playwright Tests]
    end
    
    subgraph "Dev Environment"
        NIX[Nix Shell]
    end
    
    UI --> API_CLIENT
    API_CLIENT --> API
    PAGES --> UI
    API --> HANDLERS
    HANDLERS --> SERVICES
    SERVICES --> REPO
    REPO --> DB
    E2E --> UI
    E2E --> API
    NIX -.provides.-> UI
    NIX -.provides.-> API
    NIX -.provides.-> E2E
```

## Components and Interfaces

### Frontend Components (Next.js)

#### 1. Pages
- **Home Page (`/`)**: Landing page with navigation to brew recording and history
- **Brew Recording Page (`/brew/new`)**: Form for creating new brew sessions
- **Brew History Page (`/brew/history`)**: List view of all brew sessions
- **Brew Detail Page (`/brew/[id]`)**: Detailed view of a single brew session

#### 2. React Components
- **BrewForm**: Form component for recording brew sessions
  - Props: `onSubmit: (data: BrewSession) => Promise<void>`, `initialData?: BrewSession`
  - Handles validation and user input
  
- **BrewList**: Component for displaying brew history
  - Props: `brews: BrewSession[]`, `onBrewClick: (id: string) => void`
  - Implements pagination
  
- **BrewCard**: Individual brew session card
  - Props: `brew: BrewSession`, `onClick: () => void`
  - Displays summary information
  
- **BrewDetail**: Full brew session details
  - Props: `brew: BrewSession`
  - Displays all recorded parameters

#### 3. API Client
- **brewApi.ts**: Centralized API client using fetch
  - `createBrew(data: CreateBrewRequest): Promise<BrewSession>`
  - `getBrews(page?: number, limit?: number): Promise<BrewListResponse>`
  - `getBrewById(id: string): Promise<BrewSession>`

### Backend Components (Rust)

#### 1. Web Framework: Axum
- Lightweight, ergonomic web framework
- Built on tokio for async runtime
- Type-safe routing and handlers

#### 2. API Handlers (`src/handlers/`)
- **brew_handlers.rs**: HTTP request handlers
  - `create_brew`: POST /api/brews
  - `get_brews`: GET /api/brews?page=&limit=
  - `get_brew_by_id`: GET /api/brews/:id

#### 3. Services (`src/services/`)
- **brew_service.rs**: Business logic layer
  - Validates brew session data
  - Coordinates between handlers and repository
  - Implements pagination logic

#### 4. Repository (`src/repository/`)
- **brew_repository.rs**: Data access layer
  - CRUD operations for brew sessions
  - Uses SQLx for type-safe SQL queries
  - Handles database transactions

#### 5. Database: SQLite
- Lightweight, file-based database
- Suitable for single-user or small-scale deployments
- Easy to set up in development

### Development Environment (Nix)

#### shell.nix Configuration
Provides:
- Node.js (v20.x) for Next.js development
- Rust toolchain (stable) with cargo
- Playwright and browser binaries
- SQLite
- Development utilities (git, curl, etc.)

## Data Models

### BrewSession

```typescript
// Frontend TypeScript
interface BrewSession {
  id: string;
  brewMethod: string;
  coffeeOrigin: string;
  grinderUsed: string;
  grindSize: string;
  grindRange: string;
  waterTemperature: number; // Celsius
  brewTime: number; // seconds
  tastingNotes: string;
  createdAt: string; // ISO 8601 timestamp
}

interface CreateBrewRequest {
  brewMethod: string;
  coffeeOrigin: string;
  grinderUsed: string;
  grindSize: string;
  grindRange: string;
  waterTemperature: number;
  brewTime: number;
  tastingNotes: string;
}

interface BrewListResponse {
  brews: BrewSession[];
  total: number;
  page: number;
  limit: number;
}
```

```rust
// Backend Rust
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct BrewSession {
    pub id: String,
    pub brew_method: String,
    pub coffee_origin: String,
    pub grinder_used: String,
    pub grind_size: String,
    pub grind_range: String,
    pub water_temperature: f32,
    pub brew_time: i32,
    pub tasting_notes: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateBrewRequest {
    pub brew_method: String,
    pub coffee_origin: String,
    pub grinder_used: String,
    pub grind_size: String,
    pub grind_range: String,
    pub water_temperature: f32,
    pub brew_time: i32,
    pub tasting_notes: String,
}

#[derive(Debug, Serialize)]
pub struct BrewListResponse {
    pub brews: Vec<BrewSession>,
    pub total: i64,
    pub page: i32,
    pub limit: i32,
}
```

### Database Schema

```sql
CREATE TABLE brew_sessions (
    id TEXT PRIMARY KEY,
    brew_method TEXT NOT NULL,
    coffee_origin TEXT NOT NULL,
    grinder_used TEXT NOT NULL,
    grind_size TEXT NOT NULL,
    grind_range TEXT NOT NULL,
    water_temperature REAL NOT NULL CHECK(water_temperature >= 0 AND water_temperature <= 100),
    brew_time INTEGER NOT NULL,
    tasting_notes TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_created_at ON brew_sessions(created_at DESC);
```

## Error Handling

### Frontend Error Handling
- Use try-catch blocks for API calls
- Display user-friendly error messages via toast notifications or error components
- Implement error boundaries for React component errors
- Log errors to console in development mode

### Backend Error Handling
- Custom error types using `thiserror` crate
- HTTP status codes:
  - 200: Success
  - 201: Created
  - 400: Bad Request (validation errors)
  - 404: Not Found
  - 500: Internal Server Error
- Structured error responses:
```rust
#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub details: Option<Vec<String>>,
}
```

### Validation
- Frontend: Real-time validation using form state
- Backend: Validation using `validator` crate or custom validation logic
- Required fields: brew_method, coffee_origin, grinder_used, grind_size, grind_range, water_temperature, brew_time
- Water temperature range: 0-100°C
- Brew time: positive integer

## Testing Strategy

### Unit Tests

#### Frontend (Jest + React Testing Library)
- Test individual React components in isolation
- Test form validation logic
- Test API client functions with mocked responses
- Coverage target: 80%+

#### Backend (Rust built-in testing)
- Test service layer business logic
- Test repository layer with in-memory SQLite
- Test validation functions
- Test error handling
- Coverage target: 80%+

### Integration Tests

#### Backend
- Test API endpoints with test database
- Test complete request/response cycles
- Test database migrations

### End-to-End Tests (Playwright)

Test scenarios:
1. **Create Brew Session Flow**
   - Navigate to brew recording page
   - Fill in all fields
   - Submit form
   - Verify success message
   - Verify brew appears in history

2. **View Brew History Flow**
   - Navigate to history page
   - Verify brews are displayed
   - Click on a brew
   - Verify detail page shows correct information

3. **Validation Flow**
   - Attempt to submit form with missing fields
   - Verify validation errors appear
   - Attempt to submit with invalid temperature
   - Verify temperature validation error

4. **Pagination Flow**
   - Create 25+ brew sessions
   - Navigate to history page
   - Verify pagination controls appear
   - Navigate between pages
   - Verify correct brews are displayed

### Test Environment Setup
- Use separate test database
- Seed test data before tests
- Clean up test data after tests
- Run backend and frontend in test mode
- Use Playwright's built-in fixtures for browser automation

## API Endpoints

### POST /api/brews
Create a new brew session

**Request Body:**
```json
{
  "brewMethod": "Pour Over",
  "coffeeOrigin": "Ethiopia",
  "grinderUsed": "Comandante",
  "grindSize": "Medium-Fine",
  "grindRange": "15",
  "waterTemperature": 93,
  "brewTime": 180,
  "tastingNotes": "Floral notes with citrus finish"
}
```

**Response (201):**
```json
{
  "id": "uuid-here",
  "brewMethod": "Pour Over",
  "coffeeOrigin": "Ethiopia",
  "grinderUsed": "Comandante",
  "grindSize": "Medium-Fine",
  "grindRange": "15",
  "waterTemperature": 93,
  "brewTime": 180,
  "tastingNotes": "Floral notes with citrus finish",
  "createdAt": "2026-01-24T10:30:00Z"
}
```

### GET /api/brews
Get paginated list of brew sessions

**Query Parameters:**
- `page` (optional, default: 1)
- `limit` (optional, default: 20)

**Response (200):**
```json
{
  "brews": [...],
  "total": 42,
  "page": 1,
  "limit": 20
}
```

### GET /api/brews/:id
Get a specific brew session by ID

**Response (200):**
```json
{
  "id": "uuid-here",
  "brewMethod": "Pour Over",
  ...
}
```

**Response (404):**
```json
{
  "error": "Brew session not found"
}
```

## Technology Stack Summary

- **Frontend**: Next.js 14 (App Router), React 18, TypeScript, Tailwind CSS
- **Backend**: Rust, Axum, SQLx, SQLite, Tokio
- **Testing**: Playwright, Jest, React Testing Library, Rust built-in tests
- **Dev Environment**: Nix shell
- **Additional Libraries**:
  - Frontend: `date-fns` for date formatting, `react-hook-form` for form management
  - Backend: `serde` for serialization, `uuid` for ID generation, `chrono` for timestamps, `tower-http` for CORS
