-- Add brewer_id to brew_methods table to tie methods to brewers
ALTER TABLE brew_methods ADD COLUMN brewer_id TEXT;

-- Create index for faster queries by brewer
CREATE INDEX idx_brew_methods_brewer_id ON brew_methods(brewer_id);
