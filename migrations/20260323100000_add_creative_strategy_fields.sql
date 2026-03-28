-- Migration: Add creative strategy fields (if not exists in older databases)
-- This migration is for databases created before the full schema was defined
-- For fresh installs, these columns are already in 001_init_postgresql.sql

-- PostgreSQL version: Add columns only if they don't exist
DO $$ 
BEGIN 
    -- Add core_message column if it doesn't exist
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'creative_strategies' AND column_name = 'core_message'
    ) THEN
        ALTER TABLE creative_strategies ADD COLUMN core_message TEXT;
    END IF;

    -- Add scene_plan column if it doesn't exist
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'creative_strategies' AND column_name = 'scene_plan'
    ) THEN
        ALTER TABLE creative_strategies ADD COLUMN scene_plan JSONB;
    END IF;

    -- Add shot_plan column if it doesn't exist
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'creative_strategies' AND column_name = 'shot_plan'
    ) THEN
        ALTER TABLE creative_strategies ADD COLUMN shot_plan JSONB;
    END IF;

    -- Add emotion_tone column if it doesn't exist
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'creative_strategies' AND column_name = 'emotion_tone'
    ) THEN
        ALTER TABLE creative_strategies ADD COLUMN emotion_tone TEXT;
    END IF;

    -- Add cta column if it doesn't exist
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'creative_strategies' AND column_name = 'cta'
    ) THEN
        ALTER TABLE creative_strategies ADD COLUMN cta TEXT;
    END IF;

    -- Add score column if it doesn't exist
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'creative_strategies' AND column_name = 'score'
    ) THEN
        ALTER TABLE creative_strategies ADD COLUMN score INTEGER DEFAULT 0;
    END IF;
END $$;

-- Note: This migration will be skipped for new databases where columns already exist