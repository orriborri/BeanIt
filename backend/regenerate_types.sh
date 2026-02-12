#!/bin/bash
# Script to regenerate TypeScript types

echo "Regenerating TypeScript types..."

# Remove old types
rm -f types/*.ts

# Build and run the generate-types binary
cargo build --bin generate-types
cargo run --bin generate-types

echo "TypeScript types regenerated successfully!"