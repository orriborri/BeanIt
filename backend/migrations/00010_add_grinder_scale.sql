-- Add grinder scale columns
ALTER TABLE grinders ADD COLUMN scale_type TEXT;
ALTER TABLE grinders ADD COLUMN scale_min TEXT;
ALTER TABLE grinders ADD COLUMN scale_max TEXT;
