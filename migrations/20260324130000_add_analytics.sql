-- Migration: Add analytics functionality
-- Created: 2026-03-24

-- Note: feedback_records table is already created in 001_init_postgresql.sql
-- This migration adds analytics_events table for tracking user behavior

-- Analytics events table for user behavior tracking
CREATE TABLE IF NOT EXISTS analytics_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    event_type TEXT NOT NULL, -- view, click, conversion, like, dislike, share
    resource_type TEXT, -- product, asset, task
    resource_id UUID,
    value DOUBLE PRECISION,
    metadata JSONB,
    session_id TEXT,
    ip_address INET,
    user_agent TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for analytics queries
CREATE INDEX IF NOT EXISTS idx_analytics_events_user ON analytics_events(user_id);
CREATE INDEX IF NOT EXISTS idx_analytics_events_event_type ON analytics_events(event_type);
CREATE INDEX IF NOT EXISTS idx_analytics_events_resource ON analytics_events(resource_type, resource_id);
CREATE INDEX IF NOT EXISTS idx_analytics_events_created ON analytics_events(created_at);
CREATE INDEX IF NOT EXISTS idx_analytics_events_session ON analytics_events(session_id);
CREATE INDEX IF NOT EXISTS idx_analytics_events_event_created ON analytics_events(event_type, created_at);

-- GIN index for JSONB metadata
CREATE INDEX IF NOT EXISTS idx_analytics_metadata_gin ON analytics_events USING GIN (metadata) 
    WHERE metadata IS NOT NULL;

-- Comments
COMMENT ON TABLE analytics_events IS 'User behavior analytics events';
COMMENT ON COLUMN analytics_events.event_type IS 'Event type: view, click, conversion, like, dislike, share';
COMMENT ON COLUMN analytics_events.value IS 'Event value (e.g., watch duration, click position)';
COMMENT ON COLUMN analytics_events.metadata IS 'Additional metadata in JSON format';
