---
inclusion: always
---
use tdd

# General Coding Guidelines
we shouls follow SOLID codeing princples
We should reuse code as much as possible
we should use coi
file that is over 300 rows are often too large
## Core Principles

- Write self-explanatory code where names and structure reveal intent
- Fail fast: validate inputs early, return errors immediately
- Single responsibility: each function/module does one thing well
- Explicit over implicit: make behavior obvious, avoid hidden side effects
- Fix all linter warnings and errors - never ignore them

## Error Handling

Handle all errors explicitly with actionable messages:

- No silent failures - every error must be handled
- Include context: what failed, why it failed, what was expected
- Use `Result<T, E>` in Rust, try/catch in TypeScript
- Return user-friendly messages in responses, log technical details server-side

Error message format: `"Failed to [action]: [reason], got [actual value]"`

Example: `"Failed to create brew session: temperature must be between 0-100°C, got 150°C"`

## Naming Conventions

- Use descriptive names that reveal intent
- Allowed abbreviations: id, url, http, api, db
- Booleans: `is_valid`, `has_permission`, `can_update`
- Functions: verb phrases like `create_session`, `validate_temperature`
- Constants: `SCREAMING_SNAKE_CASE` (Rust), `UPPER_CASE` (TypeScript)
- Files: `snake_case.rs` (Rust), `kebab-case.ts` (TypeScript)

## Code Documentation

- Prioritize self-documenting code over comments
- Comment the "why", not the "what"
- Document public APIs and non-obvious business rules
- Use `TODO:`, `FIXME:`, `NOTE:` prefixes for actionable comments

## Security

Enforce these rules without exception:

- Validate all user inputs at entry points (handlers/controllers)
- Use parameterized queries only (SQLx provides this)
- Never log sensitive data: passwords, tokens, API keys, PII
- Store secrets in environment variables, never hardcode
- Apply principle of least privilege

## Performance

- Prioritize readability first, optimize when profiling shows need
- Choose appropriate data structures:
  - `HashMap`/`Map` for O(1) lookups
  - `Vec`/`Array` for sequential access
  - `HashSet`/`Set` for uniqueness checks
- Batch database operations to prevent N+1 queries

## Architecture

This project uses layered architecture:

1. **Handlers**: HTTP request/response handling (thin layer, no business logic)
2. **Services**: Business logic and validation (core logic lives here)
3. **Repository**: Database operations (CRUD only, no validation)
4. **Models**: Shared data structures

Rules:
- Validate in service layer, not handlers or repository
- Pass data between layers without leaking implementation details
- Keep each layer focused on its single responsibility