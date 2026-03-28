#!/bin/bash

# Initialize database
echo "Initializing database..."

# Create database if not exists
if [ ! -f "dev.db" ]; then
    echo "Creating new database..."
    sqlite3 dev.db ""
fi

# Create tables
sqlite3 dev.db <<EOF
-- Users table
CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,
    email TEXT UNIQUE,
    password TEXT,
    created_at TEXT,
    updated_at TEXT
);

-- Products table
CREATE TABLE IF NOT EXISTS products (
    id TEXT PRIMARY KEY,
    user_id TEXT,
    name TEXT,
    category TEXT,
    sell_points TEXT,
    market TEXT,
    language TEXT,
    images TEXT,
    link TEXT,
    brand_id TEXT,
    created_at TEXT,
    updated_at TEXT
);

-- Creative strategies table
CREATE TABLE IF NOT EXISTS creative_strategy (
    id TEXT PRIMARY KEY,
    product_id TEXT,
    hook TEXT,
    core_message TEXT,
    scene_plan TEXT,
    shot_plan TEXT,
    emotion_tone TEXT,
    cta TEXT,
    score INTEGER DEFAULT 0,
    platform TEXT,
    locale TEXT,
    status TEXT,
    created_at TEXT,
    updated_at TEXT,
    FOREIGN KEY (product_id) REFERENCES products(id)
);

-- Generation tasks table
CREATE TABLE IF NOT EXISTS generation_task (
    id TEXT PRIMARY KEY,
    product_id TEXT,
    task_type TEXT,
    status TEXT DEFAULT 'pending',
    input TEXT,
    output TEXT,
    error_message TEXT,
    retry_count INTEGER DEFAULT 0,
    created_at TEXT,
    updated_at TEXT,
    FOREIGN KEY (product_id) REFERENCES products(id)
);

-- Assets table
CREATE TABLE IF NOT EXISTS asset (
    id TEXT PRIMARY KEY,
    task_id TEXT,
    type TEXT,
    url TEXT,
    size TEXT,
    aspect_ratio TEXT,
    locale TEXT,
    version INTEGER DEFAULT 1,
    created_at TEXT,
    FOREIGN KEY (task_id) REFERENCES generation_task(id)
);

-- Asset content table for text-based assets
CREATE TABLE IF NOT EXISTS asset_content (
    id TEXT PRIMARY KEY,
    asset_id TEXT,
    content TEXT,
    created_at TEXT,
    FOREIGN KEY (asset_id) REFERENCES asset(id)
);

-- Brand profiles table
CREATE TABLE IF NOT EXISTS brand_profile (
    id TEXT PRIMARY KEY,
    user_id TEXT,
    logo TEXT,
    brand_color TEXT,
    font TEXT,
    tone_of_voice TEXT,
    banned_words TEXT,
    banned_visuals TEXT,
    created_at TEXT,
    updated_at TEXT
);

-- Prompt templates table
CREATE TABLE IF NOT EXISTS prompt_template (
    id TEXT PRIMARY KEY,
    type TEXT,
    name TEXT,
    content TEXT,
    platform TEXT,
    locale TEXT,
    status TEXT DEFAULT 'active',
    created_at TEXT,
    updated_at TEXT
);

-- Template versions table
CREATE TABLE IF NOT EXISTS template_version (
    id TEXT PRIMARY KEY,
    template_id TEXT,
    content TEXT,
    version INTEGER,
    created_at TEXT,
    FOREIGN KEY (template_id) REFERENCES prompt_template(id)
);

-- Feedback records table
CREATE TABLE IF NOT EXISTS feedback_record (
    id TEXT PRIMARY KEY,
    asset_id TEXT,
    ctr REAL,
    cvr REAL,
    notes TEXT,
    rating INTEGER,
    created_at TEXT,
    FOREIGN KEY (asset_id) REFERENCES asset(id)
);

-- API credentials table
CREATE TABLE IF NOT EXISTS api_credential (
    id TEXT PRIMARY KEY,
    user_id TEXT,
    provider TEXT,
    api_key TEXT,
    created_at TEXT,
    updated_at TEXT
);

-- Add indexes for better performance
EOF

# Create indexes separately
sqlite3 dev.db <<EOF2
CREATE INDEX IF NOT EXISTS idx_product_category ON products(category);
CREATE INDEX IF NOT EXISTS idx_generation_task_status ON generation_task(status);
CREATE INDEX IF NOT EXISTS idx_creative_strategy_product ON creative_strategy(product_id);
CREATE INDEX IF NOT EXISTS idx_asset_task ON asset(task_id);
EOF2

echo "Database initialized successfully!"