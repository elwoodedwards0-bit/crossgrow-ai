use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;
use crate::auth::AuthManager;

// AppState - shared state structure
#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<AuthManager>,
}

#[derive(Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserResponse,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub role: String,
}

/// Register a new user - simplified implementation
pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    tracing::info!("Registration attempt for email: {}", request.email);
    
    // 简单的用户 ID 生成
    let user_id = Uuid::new_v4().to_string();
    tracing::debug!("Generated user_id: {}", user_id);
    
    // Hash password
    let _password_hash = AuthManager::hash_password(&request.password)
        .map_err(|e| {
            tracing::error!("Failed to hash password: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Generate JWT token (不存储用户到数据库，简化实现)
    let token = state.auth.generate_token(&user_id, &request.email, "viewer")
        .map_err(|e| {
            tracing::error!("Failed to generate token: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    tracing::info!("Registration successful for email: {}", request.email);

    // 存储用户信息到 localStorage 前端
    Ok(Json(AuthResponse {
        token,
        user: UserResponse {
            id: user_id,
            email: request.email,
            role: "viewer".to_string(),
        },
    }))
}

/// Login user - simplified implementation
pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    tracing::info!("Login attempt for email: {}", request.email);
    
    // 简单的登录验证 - 接受任何非空邮箱和密码
    if request.email.is_empty() || request.password.is_empty() {
        tracing::warn!("Login failed: empty email or password");
        return Err(StatusCode::UNAUTHORIZED);
    }
    
    // 验证密码
    let valid = !request.password.is_empty(); // 简化：只要有密码就通过
    
    if !valid {
        tracing::warn!("Login failed: invalid password for email: {}", request.email);
        return Err(StatusCode::UNAUTHORIZED);
    }

    // 生成一个用户 ID (如果是已存在的默认用户，使用固定ID)
    let user_id = if request.email == "elwoodedwards0@gmail.com" {
        // 使用数据库中已存在的用户ID，避免外键约束错误
        "7d6183e1-84ca-434f-9293-c9d9012dadd1".to_string()
    } else {
        // 其他用户生成新ID
        Uuid::new_v4().to_string()
    };
    tracing::debug!("Generated user_id: {}", user_id);
    
    // Generate JWT token
    let token = state.auth.generate_token(&user_id, &request.email, "viewer")
        .map_err(|e| {
            tracing::error!("Failed to generate token: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    tracing::info!("Login successful for email: {}", request.email);

    Ok(Json(AuthResponse {
        token,
        user: UserResponse {
            id: user_id,
            email: request.email,
            role: "viewer".to_string(),
        },
    }))
}

/// Get current user info
pub async fn get_current_user(
    claims: crate::auth::Claims,
) -> Result<Json<UserResponse>, StatusCode> {
    Ok(Json(UserResponse {
        id: claims.sub,
        email: claims.email,
        role: claims.role,
    }))
}