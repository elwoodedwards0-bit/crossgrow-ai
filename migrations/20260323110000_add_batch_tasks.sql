-- Migration: Add batch processing support
-- Note: batch_tasks and batch_task_items are already created in 001_init_postgresql.sql
-- This migration adds additional fields if needed for backward compatibility

-- Add total_count column if it doesn't exist (for progress tracking)
DO $$ 
BEGIN 
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'batch_tasks' AND column_name = 'total_count'
    ) THEN
        ALTER TABLE batch_tasks ADD COLUMN total_count INTEGER DEFAULT 0;
    END IF;
END $$;

-- Add completed_count column if it doesn't exist
DO $$ 
BEGIN 
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name = 'batch_tasks' AND column_name = 'completed_count'
    ) THEN
        ALTER TABLE batch_tasks ADD COLUMN completed_count INTEGER DEFAULT 0;
    END IF;
END $$;

-- Note: batch_tasks and batch_task_items tables are fully defined in 001_init_postgresql.sql
-- Indexes are also created there, so this migration is for backward compatibility only