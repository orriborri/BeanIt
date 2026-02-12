-- Add feedback fields to brew_sessions table
ALTER TABLE brew_sessions ADD COLUMN rating INTEGER;
ALTER TABLE brew_sessions ADD COLUMN feedback TEXT;