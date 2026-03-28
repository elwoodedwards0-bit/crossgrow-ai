# CrossGrow AI - 跨境电商智能内容生成平台

🚀 **一站式 AI 驱动的商品内容生成工具**

CrossGrow AI 是一个专为跨境电商设计的智能内容生成平台，利用先进的 AI 技术自动生成高质量的商品图片、视频和文案，帮助卖家快速创建多语言、多平台的营销内容。

## ✨ 核心功能

### 🎯 商品理解引擎
- 智能分析商品特性和卖点
- 自动识别目标受众和使用场景
- 评估价格定位和视觉风格

### 🎨 创意策略生成
- 一键生成 3 个不同方向的创意策略
- 问题解决方案型
- 生活方式展示型
- 对比展示型

### 📝 内容生成
- **图片生成**: 支持多种尺寸和风格
- **视频创作**: 模板化视频制作
- **文案撰写**: 多语言文案自动生成

### 👥 团队协作
- 角色权限管理（超级管理员、团队管理员、编辑、查看者）
- 审核流程（批准/拒绝）
- 版本管理和对比

### 📊 数据分析
- CTR/CVR 追踪
- A/B 测试支持
- 表现最好的素材排行

## 🛠️ 技术栈

### 后端
- **语言**: Rust
- **框架**: Axum (Tokio)
- **数据库**: PostgreSQL
- **缓存**: Redis
- **认证**: JWT + bcrypt

### 前端
- **框架**: Next.js 14 (App Router)
- **语言**: TypeScript
- **样式**: Tailwind CSS
- **图表**: Recharts (计划中)

### AI Provider
- Claid.ai (图片处理)
- Creatify AI (视频生成)
- 自定义 LLM 集成

## 🚀 快速开始

### 方法一：使用自动脚本（推荐）

```bash
# 克隆仓库
git clone <repository-url>
cd crossgrow-ai

# 运行设置脚本
chmod +x setup.sh
./setup.sh
```

### 方法二：手动安装

#### 1. 安装依赖

```bash
# macOS
brew install postgresql redis

# 启动服务
brew services start postgresql
brew services start redis
```

#### 2. 配置数据库

```bash
# 创建数据库和用户
createuser -s postgres
psql -U postgres

CREATE DATABASE crossgrow_db;
CREATE USER crossgrow WITH PASSWORD 'password';
GRANT ALL PRIVILEGES ON DATABASE crossgrow_db TO crossgrow;
\q

# 运行迁移
psql -U crossgrow -d crossgrow_db -f migrations/001_init_postgresql.sql
```

#### 3. 环境变量

创建 `.env` 文件：

```bash
DATABASE_URL="postgresql://crossgrow:password@localhost:5432/crossgrow_db?schema=public"
JWT_SECRET="your-super-secret-key-change-this-in-production"
REDIS_URL="redis://127.0.0.1:6379"
CLAUD_API_KEY="your-claud-api-key"
CREATIFY_API_KEY="your-creatify-api-key"
```

#### 4. 安装依赖

```bash
# 后端
cd apps/api
cargo build

# 前端
cd apps/web
npm install
```

#### 5. 启动应用

```bash
# Terminal 1 - API
cd apps/api
cargo run

# Terminal 2 - Web
cd apps/web
npm run dev
```

访问 http://localhost:3000/dashboard

## 📁 项目结构

```
crossgrow-ai/
├── apps/
│   ├── api/              # Rust 后端
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── db.rs
│   │   │   ├── auth.rs
│   │   │   ├── products.rs
│   │   │   └── ...
│   │   └── Cargo.toml
│   └── web/              # Next.js 前端
│       ├── src/app/
│       │   ├── dashboard/
│       │   ├── products/
│       │   ├── generate/
│       │   └── analytics/
│       └── package.json
├── migrations/           # 数据库迁移
├── prisma/              # Prisma schema
├── setup.sh             # 快速启动脚本
└── README.md
```

## 🔑 API 端点

### 认证
- `POST /api/auth/register` - 用户注册
- `POST /api/auth/login` - 用户登录
- `GET /api/auth/me` - 获取当前用户

### 商品管理
- `GET /api/products` - 获取商品列表
- `POST /api/products` - 创建商品
- `GET /api/products/:id` - 获取商品详情
- `PUT /api/products/:id` - 更新商品
- `DELETE /api/products/:id` - 删除商品
- `POST /api/products/:id/understand` - 商品理解

### 创意策略
- `GET /api/products/:id/strategies` - 获取策略列表
- `POST /api/products/:id/strategies` - 生成新策略

### 内容生成
- `POST /api/generation-tasks` - 创建生成任务
- `GET /api/generation-tasks/:id` - 获取任务状态
- `POST /api/generation-tasks/:id/approve` - 批准任务
- `POST /api/generation-tasks/:id/reject` - 拒绝任务
- `POST /api/generation-tasks/:id/export` - 导出任务

### 数据分析
- `GET /api/analytics` - 获取分析数据
- `GET /api/dashboard` - 获取仪表板数据

## 📋 实现进度

✅ **已完成**
- [x] 商品理解引擎
- [x] 创意策略生成（3 个版本）
- [x] 审核流程
- [x] PostgreSQL 数据库迁移
- [x] JWT 认证系统
- [x] 前端页面（商品详情、结果页、数据分析）

⏳ **进行中/计划中**
- [ ] 导出功能（多尺寸、多格式）
- [ ] 错误处理（日志、重试、告警）
- [ ] 版本管理 UI
- [ ] Claid/Creatify Provider 接入
- [ ] Redis 队列
- [ ] CTR/CVR 深度分析

## 🧪 测试

```bash
# 后端测试
cd apps/api
cargo test

# 前端测试
cd apps/web
npm test
```

## 📖 文档

- [迁移指南](MIGRATION_GUIDE.md)
- [认证实现](AUTH_IMPLEMENTATION.md)
- [实现总结](IMPLEMENTATION_SUMMARY.md)

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

## 📄 许可证

MIT License

## 📞 联系方式

如有问题或建议，请创建 Issue 或联系开发团队。

---

**CrossGrow AI** - 让跨境电商内容生成更简单！🌟
