---
inclusion: fileMatch
fileMatchPattern: ['**/*.ts', '**/*.tsx', '**/*.js', '**/*.jsx']
---

# TypeScript Guidelines

## Type System

**Critical**: Use OpenAPI-generated types - never create manual types for backend models.

- Import types from `frontend/types/api.ts` (generated from OpenAPI spec)
- Enable strict mode in `tsconfig.json`
- Avoid `any` - use `unknown` for uncertain types
- Use discriminated unions for complex state
- Explicit return types on all exported functions

## Code Style

- `const` over `let`, never `var`
- Optional chaining (`?.`) and nullish coalescing (`??`) over manual checks
- Functional programming patterns preferred
- Treat lint warnings as errors

## Next.js 14 App Router

**Server Components by default** - only add `'use client'` when needed:
- User interactivity (onClick, onChange)
- React hooks (useState, useEffect)
- Browser APIs (localStorage, window)

**File conventions**:
- Routes: `app/[route]/page.tsx`
- API handlers: `app/api/[route]/route.ts`
- Loading states: `loading.tsx`
- Error boundaries: `error.tsx`

**Data fetching**: Use `async/await` in Server Components, fetch directly in component body.

## API Integration

**Use the type-safe API client** - never use raw fetch for backend calls.

```typescript
import { api } from '@/lib/api-client';
import type { paths } from '@/types/api';

// GET request - fully typed
const { data, error } = await api.GET('/api/grinders');
if (error) {
  // Handle error
}
// data is typed as GrinderListResponse

// POST request - typed body
const { data, error } = await api.POST('/api/grinders', {
  body: {
    name: 'C40 MK4',
    brand: 'Comandante',
    grinderType: 'Manual',
    scaleType: 'step',
    scaleMin: '0',
    scaleMax: '40'
  }
});

// DELETE request
const { error } = await api.DELETE('/api/grinders/{id}', {
  params: { path: { id: grinderId } }
});
```

**Benefits**:
- Full TypeScript autocomplete for all endpoints
- Compile-time errors for invalid requests
- Types stay in sync with backend automatically

**Regenerate types after backend changes**:
```bash
node generate-api.js
# or
moon run api:generate
```

## Styling

Tailwind CSS only - no inline styles or CSS modules.

- Mobile-first: base styles for mobile, then `sm:`, `md:`, `lg:` breakpoints
- Semantic color names: `bg-blue-500`, `text-gray-700`
- Utility classes over custom CSS

## Testing

Playwright E2E tests for user workflows:
- Full user journeys through UI
- API integration and error states
- Responsive behavior across viewports

Run tests: `npx playwright test`