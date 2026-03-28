-- Migration: Add asset version management
-- Created: 2026-03-24

-- Asset versions table
CREATE TABLE IF NOT EXISTS asset_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    version_number INTEGER NOT NULL DEFAULT 1,
    
    -- Version content
    file_url TEXT NOT NULL,
    file_size BIGINT NOT NULL,
    format TEXT NOT NULL,
    width INTEGER,
    height INTEGER,
    
    -- Version metadata
    change_description TEXT,
    created_by UUID REFERENCES users(id),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    is_current BOOLEAN DEFAULT FALSE,
    
    -- Constraints
    UNIQUE(asset_id, version_number)
);

-- Version comparison table (records differences between versions)
CREATE TABLE IF NOT EXISTS version_comparisons (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    version_1_id UUID NOT NULL REFERENCES asset_versions(id),
    version_2_id UUID NOT NULL REFERENCES asset_versions(id),
    comparison_result JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- Rollback records table
CREATE TABLE IF NOT EXISTS rollback_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    from_version_id UUID NOT NULL REFERENCES asset_versions(id),
    to_version_id UUID NOT NULL REFERENCES asset_versions(id),
    reason TEXT,
    performed_by UUID REFERENCES users(id),
    performed_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- Indexes
CREATE INDEX IF NOT EXISTS idx_asset_versions_asset_id ON asset_versions(asset_id);
CREATE INDEX IF NOT EXISTS idx_asset_versions_current ON asset_versions(is_current);
CREATE INDEX IF NOT EXISTS idx_version_comparisons_versions ON version_comparisons(version_1_id, version_2_id);
CREATE INDEX IF NOT EXISTS idx_rollback_records_asset ON rollback_records(asset_id);

-- Comments
COMMENT ON TABLE asset_versions IS 'Asset version history table';
COMMENT ON COLUMN asset_versions.asset_id IS 'Parent asset ID';
COMMENT ON COLUMN asset_versions.version_number IS 'Version number (starting from 1)';
COMMENT ON COLUMN asset_versions.is_current IS 'Is current version';
COMMENT ON COLUMN asset_versions.change_description IS 'Version change description';

COMMENT ON TABLE version_comparisons IS 'Version comparison records';
COMMENT ON TABLE rollback_records IS 'Version rollback records';
