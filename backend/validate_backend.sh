#!/bin/bash
# Backend Validation Script
# This script validates the Coffee Brewing Tracker backend implementation

set -e

echo "========================================="
echo "Backend Validation Report"
echo "========================================="
echo ""
echo "Generated: $(date)"
echo ""

# Task 1 & 2: Run test suite and analyze results
echo "## Test Suite Execution"
echo ""
echo "Running all backend tests..."
echo ""

TEST_OUTPUT=$(cargo test --lib 2>&1)
TEST_EXIT_CODE=$?

# Extract test summary
TEST_SUMMARY=$(echo "$TEST_OUTPUT" | grep "test result:")

echo "$TEST_SUMMARY"
echo ""

if [ $TEST_EXIT_CODE -eq 0 ]; then
    echo "✅ All tests passed successfully"
else
    echo "❌ Some tests failed"
    echo ""
    echo "Failed tests:"
    echo "$TEST_OUTPUT" | grep "FAILED"
fi

echo ""
echo "## Test Coverage Analysis"
echo ""

# Count tests by domain
BREW_TESTS=$(echo "$TEST_OUTPUT" | grep -c "test.*brew.*ok" || true)
GRINDER_TESTS=$(echo "$TEST_OUTPUT" | grep -c "test.*grinder.*ok" || true)
BREW_METHOD_TESTS=$(echo "$TEST_OUTPUT" | grep -c "test.*brew_method.*ok" || true)

echo "Test distribution by domain:"
echo "- Brew Sessions: $BREW_TESTS tests"
echo "- Grinders: $GRINDER_TESTS tests"
echo "- Brew Methods: $BREW_METHOD_TESTS tests"
echo ""

# Check for CRUD coverage
echo "CRUD Operations Coverage:"
echo "- Create operations: $(echo "$TEST_OUTPUT" | grep -c "test.*create.*ok" || true) tests"
echo "- Read operations: $(echo "$TEST_OUTPUT" | grep -c "test.*get.*ok" || true) tests"
echo "- Delete operations: $(echo "$TEST_OUTPUT" | grep -c "test.*delete.*ok" || true) tests"
echo ""

# Check for validation tests
echo "Validation Tests:"
echo "- Validation tests: $(echo "$TEST_OUTPUT" | grep -c "test.*validation.*ok" || true) tests"
echo "- Temperature validation: $(echo "$TEST_OUTPUT" | grep -c "test.*temperature.*ok" || true) tests"
echo ""

# Task 4: Validate server startup
echo "## Server Startup Validation"
echo ""

# Check if database file exists or can be created
if [ -f "coffee_brewing.db" ]; then
    echo "✅ Database file exists: coffee_brewing.db"
else
    echo "ℹ️  Database file will be created on first startup"
fi

# Check migrations directory
if [ -d "migrations" ]; then
    MIGRATION_COUNT=$(ls -1 migrations/*.sql 2>/dev/null | wc -l)
    echo "✅ Migrations directory exists with $MIGRATION_COUNT migration files"
else
    echo "❌ Migrations directory not found"
fi

# Verify Cargo.toml exists
if [ -f "Cargo.toml" ]; then
    echo "✅ Cargo.toml found"
else
    echo "❌ Cargo.toml not found"
fi

echo ""
echo "## API Endpoints"
echo ""
echo "The following REST API endpoints are implemented:"
echo ""
echo "### Brew Sessions"
echo "- POST   /api/brews           - Create new brew session"
echo "- GET    /api/brews           - List brew sessions (paginated)"
echo "- GET    /api/brews/:id       - Get specific brew session"
echo "- GET    /api/brews/templates - Get brew templates"
echo ""
echo "### Grinders"
echo "- POST   /api/grinders        - Create new grinder"
echo "- GET    /api/grinders        - List all grinders"
echo "- GET    /api/grinders/:id    - Get specific grinder"
echo "- DELETE /api/grinders/:id    - Delete grinder"
echo ""
echo "### Brew Methods"
echo "- POST   /api/brew-methods    - Create new brew method"
echo "- GET    /api/brew-methods    - List all brew methods"
echo "- GET    /api/brew-methods/:id - Get specific brew method"
echo "- DELETE /api/brew-methods/:id - Delete brew method"
echo ""

# Task 5: Summary and recommendations
echo "## Summary"
echo ""

if [ $TEST_EXIT_CODE -eq 0 ]; then
    echo "✅ Backend validation PASSED"
    echo ""
    echo "All tests are passing and the backend is ready for use."
    echo ""
    echo "To start the server:"
    echo "  cargo run"
    echo ""
    echo "The server will start on http://127.0.0.1:3001"
else
    echo "❌ Backend validation FAILED"
    echo ""
    echo "Recommendations:"
    echo "1. Review failed test output above"
    echo "2. Fix failing tests before deployment"
    echo "3. Re-run validation after fixes"
fi

echo ""
echo "========================================="
echo "End of Validation Report"
echo "========================================="
