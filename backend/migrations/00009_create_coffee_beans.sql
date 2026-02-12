-- Create coffee_beans table
CREATE TABLE coffee_beans (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    origin TEXT NOT NULL,
    roast_level TEXT NOT NULL,
    notes TEXT,
    created_at TEXT NOT NULL
);

-- Create index for faster queries
CREATE INDEX idx_coffee_beans_created_at ON coffee_beans(created_at);
