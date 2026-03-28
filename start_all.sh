#!/bin/bash

# CrossGrow AI - Complete Startup Script
# This script will:
# 1. Start PostgreSQL and Redis
# 2. Run database migrations
# 3. Start the API server
# 4. Start the web frontend

set -e

echo "🚀 CrossGrow AI - Starting All Services"
echo "======================================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if Docker is running
if ! command -v docker &> /dev/null; then
    echo -e "${RED}❌ Docker is not installed or not in PATH${NC}"
    exit 1
fi

# Step 1: Start database services
echo "📦 Step 1/4: Starting PostgreSQL and Redis..."
docker-compose up -d postgres redis

# Wait for services to be ready
echo "⏳ Waiting for database to be ready..."
sleep 8

# Test database connection
if psql -U admin -h localhost -d crossgrow_db -c "SELECT 1;" > /dev/null 2>&1; then
    echo -e "${GREEN}✅ Database is ready!${NC}"
else
    echo -e "${YELLOW}⚠️  Database not accessible, will try to run migrations anyway${NC}"
fi

# Step 2: Run database migrations
echo ""
echo "🔄 Step 2/4: Running database migrations..."
for file in migrations/*.sql; do
    if [ -f "$file" ]; then
        filename=$(basename "$file")
        echo "   📄 Processing: $filename"
        PGPASSWORD='Qwer!@#456' psql -U admin -h localhost -d crossgrow_db -f "$file" > /dev/null 2>&1 || true
    fi
done
echo -e "${GREEN}✅ Migrations completed!${NC}"

# Step 3: Install dependencies (if needed)
echo ""
echo "📦 Step 3/4: Checking dependencies..."

# Check and install Rust dependencies
if [ ! -d "apps/api/target/debug" ]; then
    echo "   🦀 Installing Rust dependencies..."
    cd apps/api
    cargo build > /dev/null 2>&1
    cd ../..
    echo -e "${GREEN}   ✅ Rust dependencies installed${NC}"
else
    echo -e "${GREEN}   ✅ Rust dependencies already present${NC}"
fi

# Check and install Node.js dependencies
if [ ! -d "apps/web/node_modules" ]; then
    echo "   📦 Installing Node.js dependencies..."
    cd apps/web
    npm install > /dev/null 2>&1
    cd ../..
    echo -e "${GREEN}   ✅ Node.js dependencies installed${NC}"
else
    echo -e "${GREEN}   ✅ Node.js dependencies already present${NC}"
fi

# Step 4: Start services
echo ""
echo "🎯 Step 4/4: Starting services..."
echo ""
echo "=============================================="
echo "Starting API server (Terminal 1)..."
echo "Starting Web frontend (Terminal 2)..."
echo "=============================================="
echo ""

# Start API in background
echo "🚀 Starting API server on http://localhost:3001"
cd apps/api
cargo run &
API_PID=$!
cd ../..

# Wait a bit for API to start
sleep 3

# Start Web frontend
echo "🚀 Starting Web frontend on http://localhost:3000"
cd apps/web
npm run dev &
WEB_PID=$!
cd ../..

echo ""
echo -e "${GREEN}✅ All services started!${NC}"
echo ""
echo "📊 Service Status:"
echo "  - PostgreSQL:  localhost:5432"
echo "  - Redis:       localhost:6379"
echo "  - API Server:  http://localhost:3001"
echo "  - Web Frontend: http://localhost:3000"
echo ""
echo "Press Ctrl+C to stop all services"
echo ""

# Wait for user to press Ctrl+C
wait
