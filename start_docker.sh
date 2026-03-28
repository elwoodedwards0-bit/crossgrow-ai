#!/bin/bash

# CrossGrow AI Docker 快速启动脚本

set -e

echo "🚀 CrossGrow AI - Docker 快速启动"
echo "=================================="

# 检查 Docker
if ! command -v docker &> /dev/null; then
    echo "❌ Docker 未安装，请先安装 Docker"
    exit 1
fi

if ! command -v docker-compose &> /dev/null; then
    echo "❌ Docker Compose 未安装，请先安装 Docker Compose"
    exit 1
fi

# 检查 .env 文件
if [ ! -f .env ]; then
    echo "⚠️  .env 文件不存在，创建示例配置..."
    cat > .env << EOF
# JWT Configuration
JWT_SECRET=your-super-secret-key-change-in-production
JWT_EXPIRY_HOURS=24

# Database
DATABASE_URL=postgresql://crossgrow:password@localhost:5432/crossgrow_db?schema=public

# Redis
REDIS_URL=redis://localhost:6379/

# Provider Configuration (Optional)
# CLAID_API_KEY=""
# CREATIFY_API_KEY=""
EOF
    echo "✅ .env 文件已创建，请根据需要修改配置"
fi

# 启动服务
echo ""
echo "📦 正在启动 Docker 服务..."
docker-compose up -d

# 等待服务就绪
echo ""
echo "⏳ 等待服务启动..."
sleep 10

# 检查服务状态
echo ""
echo "📊 服务状态:"
docker-compose ps

echo ""
echo "✅ 启动完成！"
echo ""
echo "访问地址:"
echo "  🌐 Web 前端：http://localhost:3000"
echo "  🔧 API 后端：http://localhost:3001"
echo "  🗄️  PostgreSQL: localhost:5432"
echo "  💾 Redis: localhost:6379"
echo ""
echo "常用命令:"
echo "  docker-compose logs -f     # 查看所有日志"
echo "  docker-compose logs api    # 查看 API 日志"
echo "  docker-compose logs web    # 查看 Web 日志"
echo "  docker-compose down        # 停止服务"
echo "  docker-compose restart     # 重启服务"
echo ""
