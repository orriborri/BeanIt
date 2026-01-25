---
inclusion: always
---

# Testing Guidelines

## Backend Testing (Rust)

### Testing Strategy

**Priority order:**
1. **Spec tests** (E2E): Test through HTTP API endpoints - highest priority
2. **Unit tests**: Only for code with business logic (validation, calculations, transformations)
3. **Integration tests**: For layers without logic (CRUD operations, database layer)

**Key principle**: Test functionality, not implementation. If there's no logic to test, use integration tests.

### Test Organization
- Use `#[cfg(test)]` modules co-located with implementation
- Place unit tests in the same file as the code they test
- Integration tests go in `tests/` directory if needed

### Test Naming
- Use descriptive snake_case names: `test_create_brew_session_validates_temperature`
- Prefix with `test_` for clarity

### Testing Patterns
- Use `#[tokio::test]` for async tests
- Use real dependencies with in-memory SQLite: `sqlite::memory:` instead of mocks
- Test validation logic thoroughly (temperature 0-100°C, required fields)
- Test error cases, not just happy paths
- Prefer integration tests over unit tests with mocks
- Test through public APIs when possible

### Database CRUD Testing Pattern

For repository/database layers without business logic, use this integration test pattern:

```rust
#[tokio::test]
async fn test_brew_session_crud() {
    // Setup: Create in-memory database
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    run_migrations(&pool).await.unwrap();
    
    // CREATE: Insert a record
    let session = create_brew_session(&pool, new_session_data).await.unwrap();
    
    // READ: Retrieve and validate creation
    let retrieved = get_brew_session(&pool, session.id).await.unwrap();
    assert_eq!(retrieved.id, session.id);
    assert_eq!(retrieved.brew_method, "V60");
    
    // UPDATE: Modify and validate changes
    let updated = update_brew_session(&pool, session.id, updated_data).await.unwrap();
    assert_eq!(updated.brew_method, "Aeropress");
    
    // DELETE: Remove and validate deletion
    delete_brew_session(&pool, session.id).await.unwrap();
    let result = get_brew_session(&pool, session.id).await;
    assert!(result.is_err()); // Should not exist
}
```

### Example Structure
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_function_name() {
        // Arrange
        // Act
        // Assert
    }
}
```

### What to Test

**Spec tests (E2E):**
- Full user workflows through HTTP endpoints
- Request/response validation
- End-to-end feature behavior

**Unit tests (only when there's logic):**
- Business logic and validation rules
- Calculations and transformations
- Complex conditional logic
- Error handling with business rules

**Integration tests (when no logic exists):**
- Database CRUD operations (create → read → update → delete cycle)
- Data persistence and retrieval
- Repository layer operations

**Don't unit test:**
- Simple getters/setters
- Pass-through functions
- Pure CRUD without validation
- Code with no conditional logic

### Running Tests
```bash
cd backend
cargo test              # Run all tests
cargo test -- --nocapture  # Show println! output
```

## General Testing Principles

- Write tests before marking features complete
- Aim for high coverage of business logic
- Keep tests fast and isolated
- Use meaningful assertions with clear failure messages
- Test boundary conditions (min/max values, empty inputs, null cases)

### Avoid Mocking

Mocking is generally a code smell that indicates tight coupling. Instead:

- **Use real implementations**: In-memory databases (SQLite), test servers, actual file systems
- **Test through public interfaces**: Focus on behavior, not implementation details
- **Refactor for testability**: If something is hard to test without mocks, the design may need improvement
- **Accept some integration**: Tests that use real dependencies are more valuable than isolated unit tests with mocks
- **Mock only external services**: Third-party APIs, payment gateways, email services - things outside your control

Benefits of avoiding mocks:
- Tests verify actual behavior, not mock expectations
- Refactoring doesn't break tests (tests are decoupled from implementation)
- Catches integration issues early
- More confidence in production behavior

Reference: https://medium.com/javascript-scene/mocking-is-a-code-smell-944a70c90a6a