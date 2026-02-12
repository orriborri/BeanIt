-- Create brew_methods table
CREATE TABLE brew_methods (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at TEXT NOT NULL
);

-- Create index for faster queries
CREATE INDEX idx_brew_methods_created_at ON brew_methods(created_at);

-- Insert some default brew methods
INSERT INTO brew_methods (id, name, description, created_at) VALUES
    ('v60-001', 'V60', 'Pour-over method using Hario V60 dripper', datetime('now')),
    ('aeropress-001', 'Aeropress', 'Immersion brewing with pressure extraction', datetime('now')),
    ('chemex-001', 'Chemex', 'Pour-over method using Chemex glass carafe', datetime('now')),
    ('french-press-001', 'French Press', 'Full immersion brewing with metal filter', datetime('now')),
    ('espresso-001', 'Espresso', 'Pressure extraction using espresso machine', datetime('now')),
    ('cold-brew-001', 'Cold Brew', 'Long extraction with cold water', datetime('now'));