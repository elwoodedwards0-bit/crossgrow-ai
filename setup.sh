#!/bin/bash

# CrossGrow AI 快速启动脚本
# 用于自动安装依赖、配置环境和启动服务

set -e

echo "🚀 CrossGrow AI 快速启动"
echo "======================"

# 检查是否已安装 Homebrew
if ! command -v brew &> /dev/null; then
    echo "❌ 未检测到 Homebrew，请先安装 Homebrew"
    echo "访问：https://brew.sh"
    exit 1
fi

echo "✅ Homebrew 已安装"

# 安装 PostgreSQL
if ! command -v psql &> /dev/null; then
    echo "📦 正在安装 PostgreSQL..."
    brew install postgresql@14
else
    echo "✅ PostgreSQL 已安装"
fi

# 安装 Redis
if ! command -v redis-cli &> /dev/null; then
    echo "📦 正在安装 Redis..."
    brew install redis
else
    echo "✅ Redis 已安装"
fi

# 启动服务
echo "🎯 启动数据库和缓存服务..."
brew services start postgresql
brew services start redis

# 等待服务启动
echo "⏳ 等待服务启动..."
sleep 3

# 创建数据库
echo "🗄️ 创建数据库..."
export PGHOST=localhost
export PGPORT=5432
export PGUSER=postgres

if ! psql -lqt | cut -d \| -f 1 | grep -qw crossgrow_db; then
    psql -c "CREATE DATABASE crossgrow_db;"
    echo "✅ 数据库 crossgrow_db 创建成功"
else
    echo "✅ 数据库已存在"
fi

# 创建用户（如果不存在）
if ! psql -tAc "SELECT 1 FROM pg_roles WHERE rolname='crossgrow'" | grep -q 1; then
    psql -c "CREATE USER crossgrow WITH PASSWORD 'password';"
    psql -c "GRANT ALL PRIVILEGES ON DATABASE crossgrow_db TO crossgrow;"
    echo "✅ 数据库用户 crossgrow 创建成功"
else
    echo "✅ 数据库用户已存在"
fi

# 运行数据库迁移
echo "🔄 运行数据库迁移..."
psql -U crossgrow -d crossgrow_db -f migrations/001_init_postgresql.sql || {
    echo "⚠️  迁移失败，可能已经运行过"
}

# 设置环境变量
echo "🔐 生成 JWT Secret..."
if [ ! -f .env ]; then
    cat > .env << EOF
DATABASE_URL="postgresql://crossgrow:password@localhost:5432/crossgrow_db?schema=public"
JWT_SECRET="$(openssl rand -hex 32)"
REDIS_URL="redis://127.0.0.1:6379"
EOF
    echo "✅ .env 文件创建成功"
else
    echo "✅ .env 文件已存在"
fi

# 安装 Rust 依赖
echo "🦀 安装 Rust 依赖..."
cd apps/api
cargo build --release
cd ../..

# 安装 Node.js 依赖
echo "📦 安装前端依赖..."
cd apps/web
npm install
cd ../..

echo ""
echo "✅ 所有准备工作完成！"
echo ""
echo "🎉 启动应用："
echo ""
echo "Terminal 1 - 启动 API:"
echo "  cd apps/api"
echo "  cargo run"
echo ""
echo "Terminal 2 - 启动 Web:"
echo "  cd apps/web"
echo "  npm run dev"
echo ""
echo "访问 http://localhost:3000/dashboard"
echo ""
