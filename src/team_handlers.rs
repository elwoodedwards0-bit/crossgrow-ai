use axum::{Json, extract::{State, Path, Query}, http::StatusCode};
use serde_json::json;
use std::sync::Arc;
use crate::db::Database;
use crate::auth::Claims;
use crate::teams;

/// 团队路由配置
pub fn configure_routes(db: Arc<Database>) -> axum::Router<Arc<Database>> {
    axum::Router::new()
        .route("/api/teams", axum::routing::get(list_teams))
        .route("/api/teams", axum::routing::post(create_team))
        .route("/api/teams/:team_id", axum::routing::get(get_team))
        .route("/api/teams/:team_id", axum::routing::put(update_team))
        .route("/api/teams/:team_id/members", axum::routing::get(list_members))
        .route("/api/teams/:team_id/members/:member_id", axum::routing::delete(remove_member))
        .route("/api/teams/:team_id/invite", axum::routing::post(invite_member))
        .route("/api/teams/invitations/:invitation_id/accept", axum::routing::post(accept_invitation))
        .route("/api/teams/:team_id/activities", axum::routing::get(get_activities))
        .route("/api/teams/resources/lock", axum::routing::post(acquire_lock))
        .route("/api/teams/resources/lock/:lock_id", axum::routing::delete(release_lock))
        .route("/api/teams/resources/:resource_type/:resource_id/lock", axum::routing::get(get_lock_status))
        .with_state(db)
}

/// 获取用户的团队列表
async fn list_teams(
    claims: Claims,
    State(db): State<Arc<Database>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let teams = teams::list_user_teams(&db, &claims.sub)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "data": teams
    })))
}

/// 创建团队
async fn create_team(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Json(request): Json<teams::CreateTeamRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let team = teams::create_team(&db, &claims.sub, request)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "data": team,
        "message": "团队创建成功"
    })))
}

/// 获取团队详情
async fn get_team(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Path(team_id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // 检查用户是否是团队成员
    check_team_access(&db, &team_id, &claims.sub).await?;
    
    let team = teams::get_team(&db, &team_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    Ok(Json(json!({
        "success": true,
        "data": team
    })))
}

/// 更新团队
async fn update_team(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Path(team_id): Path<String>,
    Json(_request): Json<teams::UpdateTeamRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // 检查管理员权限
    check_team_admin_access(&db, &team_id, &claims.sub).await?;
    
    // TODO: 实现更新逻辑
    
    Ok(Json(json!({
        "success": true,
        "message": "团队更新成功"
    })))
}

/// 获取团队成员列表
async fn list_members(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Path(team_id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // 检查用户是否是团队成员
    check_team_access(&db, &team_id, &claims.sub).await?;
    
    let members = teams::list_team_members(&db, &team_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "data": members
    })))
}

/// 移除团队成员
async fn remove_member(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Path((team_id, member_id)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // 检查管理员权限
    check_team_admin_access(&db, &team_id, &claims.sub).await?;
    
    teams::remove_member(&db, &team_id, &member_id, &claims.sub)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "message": "成员已移除"
    })))
}

/// 邀请成员加入团队
async fn invite_member(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Path(team_id): Path<String>,
    Json(request): Json<teams::InviteMemberRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // 检查用户是否有邀请权限
    check_team_access(&db, &team_id, &claims.sub).await?;
    
    let invitation = teams::invite_member(&db, &team_id, &claims.sub, request)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    // TODO: 发送邀请邮件
    
    Ok(Json(json!({
        "success": true,
        "data": invitation,
        "message": "邀请已发送"
    })))
}

/// 接受团队邀请
async fn accept_invitation(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Path(invitation_id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    teams::accept_invitation(&db, &invitation_id, &claims.sub)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "message": "已成功加入团队"
    })))
}

/// 获取团队活动历史
async fn get_activities(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Path(team_id): Path<String>,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let limit = query.get("limit").and_then(|s| s.parse::<i32>().ok()).unwrap_or(50);
    
    // 检查用户是否是团队成员
    check_team_access(&db, &team_id, &claims.sub).await?;
    
    let activities = teams::get_team_activities(&db, &team_id, limit)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "data": activities
    })))
}

/// 获取资源锁
async fn acquire_lock(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Json(request): Json<teams::AcquireLockRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // 获取用户参与的团队（用于协作）
    let user_teams = teams::list_user_teams(&db, &claims.sub)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let team_id = if !user_teams.is_empty() {
        Some(user_teams[0].id.as_str())
    } else {
        None
    };
    
    let lock = teams::acquire_resource_lock(&db, &claims.sub, team_id, request)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "data": lock,
        "message": "资源锁获取成功"
    })))
}

/// 释放资源锁
async fn release_lock(
    claims: Claims,
    State(db): State<Arc<Database>>,
    Path(lock_id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    teams::release_resource_lock(&db, &lock_id, &claims.sub)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(json!({
        "success": true,
        "message": "资源锁已释放"
    })))
}

/// 获取资源锁状态
async fn get_lock_status(
    State(db): State<Arc<Database>>,
    Path((resource_type, resource_id)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let is_locked = teams::is_resource_locked(&db, &resource_type, &resource_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let response = if is_locked {
        let lock = teams::get_resource_lock(&db, &resource_type, &resource_id)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        
        json!({
            "success": true,
            "locked": true,
            "data": lock
        })
    } else {
        json!({
            "success": true,
            "locked": false,
            "data": null
        })
    };
    
    Ok(Json(response))
}

// ========================================
// 辅助函数
// ========================================

/// 检查用户是否有团队访问权限
async fn check_team_access(
    db: &Database,
    team_id: &str,
    user_id: &str,
) -> Result<(), StatusCode> {
    let is_member: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = $2)"
    )
    .bind(team_id)
    .bind(user_id)
    .fetch_one(&db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    if !is_member {
        return Err(StatusCode::FORBIDDEN);
    }
    
    Ok(())
}

/// 检查用户是否有团队管理权限
async fn check_team_admin_access(
    db: &Database,
    team_id: &str,
    user_id: &str,
) -> Result<(), StatusCode> {
    let role: String = sqlx::query_scalar(
        "SELECT role FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(user_id)
    .fetch_one(&db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    if role != "owner" && role != "admin" {
        return Err(StatusCode::FORBIDDEN);
    }
    
    Ok(())
}
