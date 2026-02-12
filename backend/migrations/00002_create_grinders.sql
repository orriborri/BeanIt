-- Create grinders table
CREATE TABLE grinders (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    brand TEXT NOT NULL,
    grinder_type TEXT NOT NULL, -- 'Manual' or 'Electric'
    created_at TEXT NOT NULL
);

-- Create index for faster queries
CREATE INDEX idx_grinders_created_at ON grinders(created_at);