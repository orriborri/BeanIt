-- Create brew_sessions table
CREATE TABLE brew_sessions (
    id TEXT PRIMARY KEY,
    brew_method TEXT NOT NULL,
    coffee_origin TEXT NOT NULL,
    grinder_used TEXT NOT NULL,
    grind_size TEXT NOT NULL,
    grind_range TEXT NOT NULL,
    water_temperature REAL NOT NULL CHECK(water_temperature >= 0 AND water_temperature <= 100),
    brew_time INTEGER NOT NULL,
    tasting_notes TEXT NOT NULL,
    created_at TEXT NOT NULL
);

-- Create index on created_at for efficient sorting
CREATE INDEX idx_created_at ON brew_sessions(created_at DESC);
