{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    # Node.js for Next.js frontend
    nodejs_20
    
    # Rust toolchain
    rustc
    cargo
    rustfmt
    clippy
    
    # Playwright dependencies
    playwright-driver.browsers
    
    # SQLite database
    sqlite
    
    # Development utilities
    git
    curl
    pkg-config
    openssl
  ];

  # Environment variables
  shellHook = ''
    echo "Coffee Brewing Tracker Development Environment"
    echo "=============================================="
    echo "Node.js version: $(node --version)"
    echo "Rust version: $(rustc --version)"
    echo "SQLite version: $(sqlite3 --version)"
    echo ""
    echo "Available commands:"
    echo "  - cargo: Rust package manager"
    echo "  - npm/npx: Node.js package managers"
    echo "  - sqlite3: SQLite CLI"
    echo ""
    echo "To get started:"
    echo "  1. Initialize Rust backend: cd backend && cargo init"
    echo "  2. Initialize Next.js frontend: npx create-next-app@latest frontend"
    echo "  3. Install Playwright: cd frontend && npx playwright install"
    echo ""
    
    # Set Playwright environment variables
    export PLAYWRIGHT_BROWSERS_PATH=${pkgs.playwright-driver.browsers}
    export PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1
    
    # Set SQLite database path for development
    export DATABASE_URL="sqlite:./coffee_tracker.db"
  '';
}
