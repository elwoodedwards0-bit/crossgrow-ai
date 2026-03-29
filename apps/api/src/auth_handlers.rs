use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;
use crate::auth::AuthManager;
use crate::db::Database;
use sqlx::FromRow;

// AppState - shared state structure
#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<AuthManager>,
    pub db: Arc<Database>,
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
    
    // 检查用户是否已存在
    let existing_user: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE email = $1")
        .bind(&request.email)
        .fetch_optional(&state.db.pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to check existing user: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    
    if existing_user.is_some() {
        tracing::warn!("Registration failed: email already exists: {}", request.email);
        return Err(StatusCode::CONFLICT);
    }
    
    // 生成用户 ID
    let user_id_uuid: Uuid = Uuid::new_v4();
    let user_id = user_id_uuid.to_string();
    tracing::debug!("Generated user_id: {}", user_id);
    
    // Hash password
    let password_hash = AuthManager::hash_password(&request.password)
        .map_err(|e| {
            tracing::error!("Failed to hash password: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // 将用户插入数据库
    sqlx::query("INSERT INTO users (id, email, password, created_at) VALUES ($1, $2, $3, NOW())")
        .bind(user_id_uuid)
        .bind(&request.email)
        .bind(&password_hash)
        .execute(&state.db.pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to insert user into database: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Generate JWT token
    let token = state.auth.generate_token(&user_id, &request.email, "viewer")
        .map_err(|e| {
            tracing::error!("Failed to generate token: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    tracing::info!("Registration successful for email: {}", request.email);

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
    
    // 检查用户是否存在
    let existing_user: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE email = $1")
        .bind(&request.email)
        .fetch_optional(&state.db.pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to check existing user during login: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let user_id = if let Some((uid,)) = existing_user {
        uid.to_string()
    } else {
        // 用户不存在，创建新用户
        let new_user_id_uuid: Uuid = Uuid::new_v4();
        let password_hash = AuthManager::hash_password(&request.password)
            .map_err(|e| {
                tracing::error!("Failed to hash password during login: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        sqlx::query("INSERT INTO users (id, email, password, created_at) VALUES ($1, $2, $3, NOW())")
            .bind(new_user_id_uuid)
            .bind(&request.email)
            .bind(&password_hash)
            .execute(&state.db.pool)
            .await
            .map_err(|e| {
                tracing::error!("Failed to create user during login: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        new_user_id_uuid.to_string()
    };
    
    tracing::debug!("Using user_id: {}", user_id);
    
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