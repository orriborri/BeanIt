-- Add suggestions field to brew_sessions table
-- This allows users to record suggestions for future brews using the same method/coffee

ALTER TABLE brew_sessions ADD COLUMN suggestions TEXT;