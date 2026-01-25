# Implementation Plan

- [x] 1. Set up Nix shell development environment
  - Create shell.nix with Node.js, Rust toolchain, Playwright, and SQLite
  - Add development utilities and environment variables
  - Document how to enter the Nix shell
  - _Requirements: 4.1, 4.2, 4.3, 4.4_

- [x] 2. Initialize Rust backend project structure
  - Create Rust project with cargo init
  - Add dependencies to Cargo.toml (axum, tokio, sqlx, serde, uuid, chrono, tower-http)
  - Set up project directory structure (handlers, services, repository, models)
  - Create main.rs with basic server setup
  - _Requirements: 3.5_

- [x] 3. Implement database schema and migrations
  - Create SQLite database schema for brew_sessions table
  - Implement database initialization code
  - Add index on created_at column
  - Write migration script or use SQLx migrations
  - _Requirements: 3.5_

- [ ] 4. Create Rust data models and validation
  - Define BrewSession struct with SQLx FromRow derive
  - Define CreateBrewRequest struct with validation
  - Define BrewListResponse struct
  - Define ErrorResponse struct
  - Implement validation logic for water temperature (0-100°C)
  - Write unit tests for data models and validation
  - _Requirements: 1.3, 1.5, 3.4_

- [ ] 5. Implement repository layer
  - Create brew_repository.rs with database connection pool
  - Implement create_brew function with SQLx
  - Implement get_brews function with pagination support
  - Implement get_brew_by_id function
  - Write unit tests for repository functions using in-memory SQLite
  - _Requirements: 3.1, 3.2, 3.3_

- [ ] 6. Implement service layer
  - Create brew_service.rs with business logic
  - Implement brew creation with validation
  - Implement brew retrieval with pagination logic
  - Implement brew detail retrieval
  - Write unit tests for service layer
  - _Requirements: 1.2, 1.3, 2.5_

- [ ] 7. Implement API handlers and routes
  - Create brew_handlers.rs with Axum handlers
  - Implement POST /api/brews handler
  - Implement GET /api/brews handler with query parameters
  - Implement GET /api/brews/:id handler
  - Configure CORS middleware for frontend requests
  - Wire up routes in main.rs
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.6_

- [ ] 8. Write backend integration tests
  - Set up test database configuration
  - Write integration test for creating brew session
  - Write integration test for retrieving brew list
  - Write integration test for retrieving specific brew
  - Write integration test for validation errors
  - _Requirements: 3.1, 3.2, 3.3, 3.4_

- [ ] 9. Initialize Next.js frontend project
  - Create Next.js project with TypeScript and App Router
  - Install dependencies (Tailwind CSS, date-fns, react-hook-form)
  - Set up Tailwind CSS configuration
  - Create basic project structure (app, components, lib, types)
  - _Requirements: 6.1, 6.2_

- [ ] 10. Define TypeScript types and API client
  - Create types.ts with BrewSession, CreateBrewRequest, BrewListResponse interfaces
  - Create brewApi.ts with fetch-based API client
  - Implement createBrew function
  - Implement getBrews function with pagination
  - Implement getBrewById function
  - Add error handling for API calls
  - _Requirements: 3.1, 3.2, 3.3_

- [ ] 11. Create BrewForm component
  - Build form component with react-hook-form
  - Add input fields for all brew parameters (method, origin, grinder, grind size, grind range, temperature, time, notes)
  - Implement client-side validation
  - Add real-time validation feedback
  - Handle form submission
  - Display success/error messages
  - Write unit tests for BrewForm component
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 6.5_

- [ ] 12. Create brew recording page
  - Create app/brew/new/page.tsx
  - Integrate BrewForm component
  - Handle form submission with API call
  - Display loading state during submission
  - Handle success and error states
  - Implement form clearing after successful submission
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 6.3, 6.4_

- [ ] 13. Create BrewCard component
  - Build card component to display brew summary
  - Display brew method, coffee origin, grinder, grind range, date/time, and tasting notes preview
  - Make card clickable
  - Add responsive styling
  - Write unit tests for BrewCard component
  - _Requirements: 2.2_

- [ ] 14. Create BrewList component
  - Build list component to display multiple brew cards
  - Implement pagination controls
  - Handle empty state
  - Add loading state
  - Handle brew card clicks
  - Write unit tests for BrewList component
  - _Requirements: 2.1, 2.2, 2.4, 2.5_

- [ ] 15. Create brew history page
  - Create app/brew/history/page.tsx
  - Fetch brew sessions from API
  - Integrate BrewList component
  - Implement pagination state management
  - Handle navigation to brew detail page
  - Display loading and error states
  - _Requirements: 2.1, 2.2, 2.4, 2.5, 6.3, 6.4_

- [ ] 16. Create BrewDetail component
  - Build component to display full brew session details
  - Display all brew parameters
  - Format date/time appropriately
  - Add responsive styling
  - Write unit tests for BrewDetail component
  - _Requirements: 2.3_

- [ ] 17. Create brew detail page
  - Create app/brew/[id]/page.tsx
  - Fetch specific brew session from API
  - Integrate BrewDetail component
  - Handle loading and error states
  - Handle not found (404) case
  - _Requirements: 2.3, 6.3, 6.4_

- [ ] 18. Create home page and navigation
  - Create app/page.tsx with landing page
  - Add navigation links to brew recording and history pages
  - Implement responsive navigation component
  - Add basic styling and layout
  - _Requirements: 6.1, 6.2_

- [ ] 19. Set up Playwright test environment
  - Install Playwright and configure playwright.config.ts
  - Set up test database configuration
  - Create test fixtures for starting backend and frontend
  - Create helper functions for test data cleanup
  - _Requirements: 5.3, 5.5_

- [ ] 20. Write Playwright test for creating brew session
  - Write test that navigates to brew recording page
  - Fill in all form fields
  - Submit form
  - Verify success message appears
  - Navigate to history page
  - Verify new brew appears in list
  - Clean up test data
  - _Requirements: 5.1, 1.1, 1.2, 1.4_

- [ ] 21. Write Playwright test for viewing brew history
  - Create test brew sessions via API
  - Navigate to history page
  - Verify brews are displayed with correct information
  - Click on a brew card
  - Verify detail page shows correct information
  - Clean up test data
  - _Requirements: 5.2, 2.1, 2.2, 2.3_

- [ ] 22. Write Playwright test for form validation
  - Navigate to brew recording page
  - Attempt to submit form with missing required fields
  - Verify validation error messages appear
  - Fill in invalid water temperature (e.g., 150°C)
  - Verify temperature validation error appears
  - Clean up test data
  - _Requirements: 5.4, 1.3, 1.5_

- [ ] 23. Write Playwright test for pagination
  - Create 25+ test brew sessions via API
  - Navigate to history page
  - Verify pagination controls are visible
  - Verify first page shows 20 brews
  - Click next page
  - Verify second page shows remaining brews
  - Clean up test data
  - _Requirements: 5.4, 2.5_

- [ ] 24. Add error handling and loading states
  - Implement error boundaries in Next.js app
  - Add toast notification system for user feedback
  - Ensure all API calls have proper error handling
  - Add loading spinners for async operations
  - Test error scenarios manually
  - _Requirements: 6.3, 6.4_

- [ ] 25. Final integration and documentation
  - Test complete application flow manually
  - Update README with setup instructions
  - Document how to run the application
  - Document how to run tests
  - Verify all requirements are met
  - _Requirements: All_
