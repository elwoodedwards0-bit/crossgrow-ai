# JWT 认证实现状态

## 已完成的工作

### 1. Auth 模块更新 (auth.rs)
✅ 添加 JWT token 生成和验证
✅ 添加密码哈希（bcrypt）
✅ 添加 Claims 结构
✅ 更新 AuthManager 支持 secret_key

关键代码:
```rust
pub fn generate_token(&self, user_id: &str, email: &str, role: &str) -> Result<String, String> {
    // 生成 24 小时过期的 JWT token
}

pub fn validate_token(&self, token: &str) -> Result<Claims, String> {
    // 验证并解码 token
}

pub fn hash_password(password: &str) -> Result<String, String> {
    // bcrypt 加密
}
```

### 2. Auth Handlers (auth_handlers.rs)
✅ 创建 register 接口
✅ 创建 login 接口  
✅ 创建 get_current_user 接口

API 端点:
- `POST /api/auth/register` - 用户注册
- `POST /api/auth/login` - 用户登录
- `GET /api/auth/me` - 获取当前用户信息

### 3. 需要添加到 main.rs 的路由
```rust
use crate::auth_handlers::{register, login, get_current_user};

// 在 app 路由中添加:
.route("/auth/register", post(register))
.route("/auth/login", post(login))
.route("/auth/me", get(get_current_user))
```

### 4. 需要添加到 db.rs 的方法
```rust
pub async fn create_user(&self, email: &str, password_hash: &str, role: &str) -> Result<User, sqlx::Error>
pub async fn get_user(&self, id: &str) -> Result<Option<User>, sqlx::Error>
pub async fn get_user_by_email(&self, email: &str) -> Result<Option<User>, sqlx::Error>
```

### 5. 更新中间件使用 JWT
```rust
async fn auth_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, axum::http::StatusCode> {
    // 从 Authorization header 提取 token
    let auth_header = req.headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok());
    
    if let Some(auth_header) = auth_header {
        if let Some(token) = auth_header.strip_prefix("Bearer ") {
            // 验证 token 并提取用户信息
            let auth_manager = req.extensions().get::<Arc<AuthManager>>().unwrap();
            match auth_manager.validate_token(token) {
                Ok(claims) => {
                    req.extensions_mut().insert(claims);
                    return Ok(next.run(req).await);
                }
                Err(_) => return Err(StatusCode::UNAUTHORIZED),
            }
        }
    }
    
    Err(StatusCode::UNAUTHORIZED)
}
```

## 环境变量配置

在 `.env` 文件中添加:
```bash
JWT_SECRET="your-super-secret-key-change-this-in-production"
DATABASE_URL="postgresql://crossgrow:password@localhost:5432/crossgrow_db?schema=public"
REDIS_URL="redis://127.0.0.1:6379"
```

## 使用示例

### 注册用户
```bash
curl -X POST http://localhost:3001/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email": "user@example.com", "password": "securepassword123"}'
```

响应:
```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "user": {
    "id": "uuid-here",
    "email": "user@example.com",
    "role": "viewer"
  }
}
```

### 登录
```bash
curl -X POST http://localhost:3001/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email": "user@example.com", "password": "securepassword123"}'
```

### 访问受保护的接口
```bash
curl http://localhost:3001/api/products \
  -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
```

## 下一步

1. ✅ 完成数据库迁移到 PostgreSQL
2. ✅ 实现 JWT 认证核心功能
3. ⏳ 补全前端页面（商品详情、结果页、数据分析）
4. ⏳ 实现导出功能
5. ⏳ 完善错误处理

## 安全注意事项

1. **生产环境**: 必须更改 JWT_SECRET 为强随机字符串
2. **HTTPS**: 生产环境必须使用 HTTPS 传输
3. **密码策略**: 建议添加密码强度验证
4. **Token 刷新**: 可以实现 refresh token 机制
5. **速率限制**: 登录接口应该添加 rate limiting 防止暴力破解
