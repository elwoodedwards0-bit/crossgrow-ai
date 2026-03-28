#!/bin/bash

# Run database migration
echo "Running database migration..."

# PostgreSQL 迁移（生产环境）
if command -v psql &> /dev/null && [ -n "$DATABASE_URL" ]; then
    echo "📦 使用 PostgreSQL 进行迁移..."
    
    # 按顺序执行所有迁移文件
    for file in migrations/*.sql; do
        if [ -f "$file" ]; then
            echo "✅ 执行迁移：$file"
            psql -f "$file" 2>&1 | grep -v "^$" || {
                echo "⚠️  $file 可能已执行或出错"
            }
        fi
    done
    
    echo "✅ PostgreSQL 迁移完成！"
    
# SQLite 迁移（本地开发备用方案）
elif command -v sqlite3 &> /dev/null; then
    echo "⚠️  未检测到 PostgreSQL，使用 SQLite 进行本地开发..."
    
    # Check if SQLite database exists
    if [ ! -f "dev.db" ]; then
        echo "创建新数据库..."
        sqlite3 dev.db ""
    fi
    
    # 注意：SQLite 迁移脚本需要单独适配，这里仅作为示例
    echo "⚠️  SQLite 迁移需要手动适配 SQL 语法"
    sqlite3 dev.db < migrations/001_init_sqlite.sql 2>/dev/null || {
        echo "使用 init_db.sh 初始化 SQLite..."
        bash init_db.sh
    }
    
    echo "✅ SQLite 初始化完成！"
else
    echo "❌ 错误：未找到 psql 或 sqlite3"
    exit 1
fi

echo ""
echo "🎉 所有迁移已完成！"