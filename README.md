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
├── shell.nix           # Nix shell configuration
├── backend/            # Rust backend (to be created)
├── frontend/           # Next.js frontend (to be created)
└── README.md          # This file
```

### Next Steps

After entering the Nix shell:

1. **Initialize Rust backend:**
   ```bash
   cargo init backend
   cd backend
   ```

2. **Initialize Next.js frontend:**
   ```bash
   npx create-next-app@latest frontend --typescript --tailwind --app
   cd frontend
   ```

3. **Install Playwright:**
   ```bash
   cd frontend
   npx playwright install
   ```

## Development Workflow

1. Enter the Nix shell: `nix-shell`
2. Start the Rust backend (from backend directory): `cargo run`
3. Start the Next.js frontend (from frontend directory): `npm run dev`
4. Run tests as needed

## Requirements

See `.kiro/specs/coffee-brewing-tracker/requirements.md` for detailed requirements.

## Design

See `.kiro/specs/coffee-brewing-tracker/design.md` for architecture and design details.

## Implementation Tasks

See `.kiro/specs/coffee-brewing-tracker/tasks.md` for the implementation plan.
