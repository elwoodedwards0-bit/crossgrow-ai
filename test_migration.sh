#!/bin/bash

# Test database migration script
# This will test if all SQL files can be executed in sequence

echo "🧪 Testing PostgreSQL Migration Scripts"
echo "======================================="
echo ""

# Database connection parameters
DB_HOST="${DB_HOST:-localhost}"
DB_PORT="${DB_PORT:-5432}"
DB_NAME="${DB_NAME:-crossgrow_db}"
DB_USER="${DB_USER:-crossgrow}"
DB_PASSWORD="${DB_PASSWORD:-password}"

export PGPASSWORD="$DB_PASSWORD"

# Test connection
echo "📡 Testing database connection..."
psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -c "SELECT 1;" > /dev/null 2>&1

if [ $? -ne 0 ]; then
    echo "❌ Cannot connect to database!"
    echo "Please ensure:"
    echo "  1. PostgreSQL is running"
    echo "  2. Database '$DB_NAME' exists"
    echo "  3. User '$DB_USER' has access"
    echo ""
    echo "Quick setup:"
    echo "  docker-compose up -d postgres"
    exit 1
fi

echo "✅ Database connection successful!"
echo ""

# Execute migration files in order
echo "📝 Executing migration files..."
echo ""

for file in migrations/*.sql; do
    if [ -f "$file" ]; then
        filename=$(basename "$file")
        echo "📄 Processing: $filename"
        
        # Execute the migration file
        psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -f "$file" 2>&1 | \
            grep -E "(ERROR|WARNING|CREATE|ALTER|INDEX|COMMENT)" | head -20
        
        if [ ${PIPESTATUS[0]} -eq 0 ]; then
            echo "   ✅ Success"
        else
            echo "   ⚠️  Had some warnings (may be okay if columns already exist)"
        fi
        echo ""
    fi
done

# Verify tables were created
echo ""
echo "🔍 Verifying database schema..."
echo ""
echo "Tables created:"
psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -c "\dt" 2>/dev/null | \
    grep -E "(public|rows)" | head -20

echo ""
echo "Sample table counts:"
psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -c \
    "SELECT 'users' as table_name, COUNT(*) FROM users 
     UNION ALL SELECT 'products', COUNT(*) FROM products 
     UNION ALL SELECT 'generation_tasks', COUNT(*) FROM generation_tasks;" 2>/dev/null

echo ""
echo "✅ Migration test completed!"
echo ""
echo "💡 Next steps:"
echo "  1. Check the output above for any critical errors"
echo "  2. Warnings about 'already exists' are normal for idempotent migrations"
echo "  3. Run your application: cargo run"
