-- Migration: Add review workflow support
-- Adds audit history and review tracking to generation tasks and assets

-- Create audit_history table if not exists
CREATE TABLE IF NOT EXISTS audit_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    task_id UUID REFERENCES generation_tasks(id) ON DELETE CASCADE,
    asset_id UUID REFERENCES assets(id) ON DELETE CASCADE,
    action VARCHAR(50) NOT NULL, -- approve, reject, request_changes
    reviewer_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    notes TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- Add review-related columns to generation_tasks if they don't exist
DO $$ 
BEGIN 
    -- Add reviewed_at column
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'generation_tasks' AND column_name = 'reviewed_at'
    ) THEN
        ALTER TABLE generation_tasks ADD COLUMN reviewed_at TIMESTAMP WITH TIME ZONE;
    END IF;

    -- Add reviewed_by column
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'generation_tasks' AND column_name = 'reviewed_by'
    ) THEN
        ALTER TABLE generation_tasks ADD COLUMN reviewed_by UUID REFERENCES users(id);
    END IF;

    -- Add review_notes column
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'generation_tasks' AND column_name = 'review_notes'
    ) THEN
        ALTER TABLE generation_tasks ADD COLUMN review_notes TEXT;
    END IF;

    -- Add exported_at column
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'generation_tasks' AND column_name = 'exported_at'
    ) THEN
        ALTER TABLE generation_tasks ADD COLUMN exported_at TIMESTAMP WITH TIME ZONE;
    END IF;
END $$;

-- Add review-related columns to assets if they don't exist
DO $$ 
BEGIN 
    -- Add status column for review workflow
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'assets' AND column_name = 'status'
    ) THEN
        ALTER TABLE assets ADD COLUMN status VARCHAR(50) DEFAULT 'pending';
    END IF;

    -- Add reviewed_at column
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'assets' AND column_name = 'reviewed_at'
    ) THEN
        ALTER TABLE assets ADD COLUMN reviewed_at TIMESTAMP WITH TIME ZONE;
    END IF;

    -- Add reviewed_by column
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'assets' AND column_name = 'reviewed_by'
    ) THEN
        ALTER TABLE assets ADD COLUMN reviewed_by UUID REFERENCES users(id);
    END IF;

    -- Add review_notes column
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'assets' AND column_name = 'review_notes'
    ) THEN
        ALTER TABLE assets ADD COLUMN review_notes TEXT;
    END IF;

    -- Add exported_at column
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'assets' AND column_name = 'exported_at'
    ) THEN
        ALTER TABLE assets ADD COLUMN exported_at TIMESTAMP WITH TIME ZONE;
    END IF;
END $$;

-- Create indexes for audit history
CREATE INDEX IF NOT EXISTS idx_audit_history_task_id ON audit_history(task_id);
CREATE INDEX IF NOT EXISTS idx_audit_history_asset_id ON audit_history(asset_id);
CREATE INDEX IF NOT EXISTS idx_audit_history_created_at ON audit_history(created_at DESC);
