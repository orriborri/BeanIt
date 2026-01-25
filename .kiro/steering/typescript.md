---
inclusion: fileMatch
fileMatchPattern: ['**/*.ts', '**/*.tsx', '**/*.js', '**/*.jsx']
---

# TypeScript & Next.js Guidelines

## Core Principles

- Treat all lint warnings as errors
- Follow strict TypeScript best practices
- Use `pnpm` as package manager

## Code Style

- Functional components with hooks only (no class components)
- `const` over `let`, never `var`
- Explicit return types on all functions
- Optional chaining (`?.`) and nullish coalescing (`??`) preferred
- Avoid `any` - use `unknown` when type is uncertain

## Next.js 14 App Router

- Server Components by default - add `'use client'` only when necessary (interactivity, hooks, browser APIs)
- Route handlers: `app/api/[route]/route.ts`
- Data fetching: `async/await` in Server Components
- Loading states: `loading.tsx` files
- Error handling: `error.tsx` boundaries

## Type Safety

- Define interfaces for API responses matching backend Rust models
- Export shared types from `types.ts` files
- Use discriminated unions for complex state
- Strict mode enabled

## API Integration

- Backend URL: `http://localhost:3001`
- Always validate response status before parsing JSON
- Handle network errors with user-friendly feedback
- Use proper error boundaries

## Styling

- Tailwind utility classes only (no inline styles)
- Mobile-first responsive design (`sm:`, `md:`, `lg:` breakpoints)
- Semantic Tailwind color names
- Clean, readable component markup

## Testing

- Playwright E2E tests for critical user flows
- Test API integration and error states
- Verify responsive behavior across viewports 