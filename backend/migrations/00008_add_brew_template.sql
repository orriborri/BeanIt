-- Add is_template field to brew_sessions table
-- This allows users to mark brew sessions as reusable templates/recipes

ALTER TABLE brew_sessions ADD COLUMN is_template BOOLEAN NOT NULL DEFAULT FALSE;