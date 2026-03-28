# CrossGrow AI PostgreSQL 迁移指南

## 已完成的更改

### 1. Cargo.toml 更新
- 将 `sqlx` 的 `sqlite` 特性改为 `postgres`
- 添加 `jsonwebtoken = "9.2"` 用于 JWT 认证
- 添加 `bcrypt = "0.15"` 用于密码加密

### 2. 数据库 Schema 更新
- 创建了 `migrations/001_init_postgresql.sql` 文件
- 支持 UUID、JSONB、枚举类型等 PostgreSQL 特性
- 添加了索引优化查询性能

### 3. .env 更新
```bash
DATABASE_URL="postgresql://crossgrow:password@localhost:5432/crossgrow_db?schema=public"
```

### 4. db.rs 更新
- 使用 `PgPool` 替代 `SqlitePool`
- 所有 SQL 查询从 SQLite 语法改为 PostgreSQL 语法（`?` → `$1`, `$2`）
- 表名从单数改为复数（符合 PostgreSQL 约定）
- 时间戳使用 `chrono::Utc::now().naive_utc()` 替代 `.to_rfc3339()`

## 待完成的步骤

### 第一步：安装 PostgreSQL
```bash
# macOS (使用 Homebrew)
brew install postgresql
brew services start postgresql

# 创建数据库和用户
createuser -s postgres
psql -U postgres
CREATE DATABASE crossgrow_db;
CREATE USER crossgrow WITH PASSWORD 'password';
GRANT ALL PRIVILEGES ON DATABASE crossgrow_db TO crossgrow;
\q
```

### 第二步：运行迁移
```bash
cd /Users/ws/RustroverProjects/crossgrow-ai
psql -U crossgrow -d crossgrow_db -f migrations/001_init_postgresql.sql
```

### 第三步：安装 Redis
```bash
# macOS (使用 Homebrew)
brew install redis
brew services start redis
```

### 第四步：构建并测试
```bash
cd apps/api
cargo build
cargo run
```

## 下一步计划

### p0_5 - 实现 JWT 认证
1. 创建 `auth.rs` 模块，实现 JWT 生成和验证
2. 添加用户注册/登录接口
3. 更新中间件以验证 JWT token
4. 在请求头中传递 `Authorization: Bearer <token>`

### p1_1 - 补全前端页面
1. 商品详情页：`/products/[id]/page.tsx`
2. 生成结果页：`/generate/[id]/page.tsx` 
3. 数据分析页：`/analytics/page.tsx`

### p1_2 - 实现导出功能
1. 后端添加导出接口支持多格式（PNG, MP4, TXT）
2. 前端添加导出 UI，选择尺寸和格式
3. 使用 FFmpeg 处理视频格式转换

### p1_3 - 完善错误处理
1. 添加日志系统（tracing + jaeger）
2. 实现重试机制（exponential backoff）
3. 添加告警通知（webhook + email）

### p1_4 - 实现版本管理 UI
1. 资产版本列表和对比
2. 复制/克隆版本功能
3. 版本回滚功能

### p2_1 - 接入真实 Provider
1. 实现 Claid.ai 图片处理 provider
2. 实现 Creatify AI 视频生成 provider
3. 添加 provider 切换和 fallback 机制

### p2_2 - 实现 Redis 队列
1. 使用 `redis-rs` crate
2. 任务入队、出队、状态追踪
3. 后台 worker 处理任务

### p2_3 - 完善数据分析
1. 添加 CTR/CVR 字段到 `feedback_records` 表
2. 实现数据分析 API
3. 前端图表展示（使用 recharts）

## 注意事项

1. **环境变量**: 确保 `.env` 文件中包含正确的数据库连接字符串
2. **Redis 连接**: 任务队列需要 Redis 服务运行在 `redis://127.0.0.1:6379`
3. **API 兼容性**: 保持 API 接口不变，只修改底层数据库实现
4. **数据迁移**: 如果需要从 SQLite 迁移数据，可以使用 Python 脚本或 Prisma migrate

## 快速测试

```bash
# 启动 PostgreSQL
brew services start postgresql

# 启动 Redis  
brew services start redis

# 运行 API
cd apps/api
cargo run

# 在另一个终端启动前端
cd apps/web
npm install
npm run dev
```

访问 http://localhost:3000/dashboard 查看仪表板
