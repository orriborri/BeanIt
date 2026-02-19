---
inclusion: always
---

# Testing Guidelines

Test files should live near the actual component that it is testing

## Testing Strategy Priority

1. **E2E tests** (Playwright): Full user workflows through UI - highest priority
2. **Spec tests**: HTTP API endpoint testing
3. **Unit tests**: Only for business logic (validation, calculations, transformations)
4. **Integration tests**: For CRUD operations without business logic

**Core principle**: Test behavior, not implementation. Avoid mocking - use real dependencies.

## Backend Testing (Rust)

### Test Organization

- Co-locate tests with implementation using `#[cfg(test)]` modules
- Use descriptive snake_case: `test_create_brew_session_validates_temperature`
- Use `#[tokio::test]` for async tests
- Run with: `cargo test` or `cargo test -- --nocapture` (for println! output)

### Database Setup for Tests

**CRITICAL**: Always use migrations, never manually create tables.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::init_db;

    async fn setup_test_db() -> SqlitePool {
        // Use in-memory database with migrations
        let pool = init_db("sqlite::memory:").await.unwrap();
        pool
    }
}
```

**Why migrations**:
- Tests use same schema as production
- Schema changes automatically propagate to tests
- No manual table creation to maintain
- Catches migration issues early

### CRUD Test Pattern

**Test order**: CREATE → validate → UPDATE → validate → DELETE → validate

```rust
#[tokio::test]
async fn test_grinder_crud_cycle() {
    let pool = setup_test_db().await;

    // CREATE
    let request = CreateGrinderRequest {
        name: "C40 MK4".to_string(),
        brand: "Comandante".to_string(),
        grinder_type: "Manual".to_string(),
        scale_type: Some("step".to_string()),
        scale_min: Some("0".to_string()),
        scale_max: Some("40".to_string()),
    };
    let created = create_grinder(&pool, request.clone()).await.unwrap();
    
    // Validate CREATE
    assert_eq!(created.name, request.name);
    assert_eq!(created.scale_type, request.scale_type);

    // READ (validate creation persisted)
    let retrieved = get_grinder_by_id(&pool, &created.id).await.unwrap();
    assert_eq!(retrieved.id, created.id);
    assert_eq!(retrieved.name, created.name);

    // UPDATE
    let update_request = CreateGrinderRequest {
        name: "Updated Name".to_string(),
        ..request
    };
    let updated = update_grinder(&pool, &created.id, update_request).await.unwrap();
    
    // Validate UPDATE
    assert_eq!(updated.name, "Updated Name");
    let retrieved = get_grinder_by_id(&pool, &created.id).await.unwrap();
    assert_eq!(retrieved.name, "Updated Name");

    // DELETE
    delete_grinder(&pool, &created.id).await.unwrap();
    
    // Validate DELETE
    let result = get_grinder_by_id(&pool, &created.id).await;
    assert!(result.is_none() || result.is_err());

    pool.close().await;
}
```

### What to Test

**Unit tests** (only when business logic exists):
- Validation rules (temperature 0-100°C, required fields, scale_type values)
- Calculations and transformations
- Complex conditional logic
- Error handling with business rules

**Integration tests** (for layers without logic):
- Full CRUD cycle (create → validate → update → validate → delete → validate)
- Data persistence and retrieval
- Repository layer operations

**Don't test**:
- Simple getters/setters
- Pass-through functions
- Pure CRUD without validation

### No Mocking Policy

Use real implementations instead of mocks:
- In-memory databases (SQLite with migrations)
- Test servers
- Actual file systems

**Only mock external services**: Third-party APIs, payment gateways, email services.

**Why**: Tests verify actual behavior, refactoring doesn't break tests, catches integration issues early.

## Frontend Testing

Use Playwright for E2E tests covering full user workflows and UI interactions.

## Testing Checklist

- Test error cases, not just happy paths
- Test boundary conditions (min/max values, empty inputs)
- Use meaningful assertions with clear failure messages
- Keep tests fast and isolated
- Always use migrations for database setup
- Follow CRUD test order: create → validate → update → validate → delete → validate
- Write tests before marking features complete