use crate::db::Database;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, Duration};
use uuid::Uuid;

/// 团队信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Team {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub owner_id: String,
    pub max_members: i32,
    pub member_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 团队成员
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamMember {
    pub id: String,
    pub team_id: String,
    pub user_id: String,
    pub user_email: Option<String>,
    pub user_name: Option<String>,
    pub role: String,
    pub joined_at: DateTime<Utc>,
}

/// 团队邀请
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamInvitation {
    pub id: String,
    pub team_id: String,
    pub team_name: String,
    pub email: String,
    pub invited_by: String,
    pub inviter_name: Option<String>,
    pub role: String,
    pub status: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// 资源锁
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceLock {
    pub id: String,
    pub resource_type: String,
    pub resource_id: String,
    pub user_id: String,
    pub user_email: Option<String>,
    pub team_id: Option<String>,
    pub locked_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub is_active: bool,
}

/// 团队活动日志
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamActivity {
    pub id: String,
    pub team_id: String,
    pub user_id: String,
    pub user_name: Option<String>,
    pub action: String,
    pub resource_type: Option<String>,
    pub resource_id: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// 创建团队请求
#[derive(Debug, Deserialize)]
pub struct CreateTeamRequest {
    pub name: String,
    pub description: Option<String>,
    pub max_members: Option<i32>,
}

/// 更新团队请求
#[derive(Debug, Deserialize)]
pub struct UpdateTeamRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub max_members: Option<i32>,
}

/// 邀请成员请求
#[derive(Debug, Deserialize)]
pub struct InviteMemberRequest {
    pub email: String,
    pub role: Option<String>,
    pub expires_in_days: Option<i64>,
}

/// 资源锁请求
#[derive(Debug, Deserialize)]
pub struct AcquireLockRequest {
    pub resource_type: String,
    pub resource_id: String,
    pub lock_duration_secs: Option<i64>,
}

/// 团队成员角色
#[allow(dead_code)]
pub enum TeamRole {
    Owner = 0,
    Admin = 1,
    Member = 2,
    Viewer = 3,
}

impl TeamRole {
    pub fn can_invite(&self) -> bool {
        matches!(self, TeamRole::Owner | TeamRole::Admin | TeamRole::Member)
    }

    pub fn can_remove_member(&self) -> bool {
        matches!(self, TeamRole::Owner | TeamRole::Admin)
    }

    pub fn can_manage_resources(&self) -> bool {
        matches!(self, TeamRole::Owner | TeamRole::Admin)
    }
}

// ========================================
// 团队管理函数
// ========================================

/// 创建团队
pub async fn create_team(
    db: &Database,
    owner_id: &str,
    request: CreateTeamRequest,
) -> Result<Team, sqlx::Error> {
    let team_id = Uuid::new_v4().to_string();
    
    let row = sqlx::query_as::<_, (String, String, Option<String>, String, i32, DateTime<Utc>, DateTime<Utc>)>(
        r#"
        INSERT INTO teams (id, name, description, owner_id, max_members)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, name, description, owner_id, max_members, created_at, updated_at
        "#
    )
    .bind(&team_id)
    .bind(&request.name)
    .bind(&request.description)
    .bind(owner_id)
    .bind(request.max_members.unwrap_or(10))
    .fetch_one(&db.pool)
    .await?;
    
    // 创建团队拥有者成员记录
    sqlx::query(
        r#"INSERT INTO team_members (team_id, user_id, role) VALUES ($1, $2, 'owner')"#
    )
    .bind(&team_id)
    .bind(owner_id)
    .execute(&db.pool)
    .await?;
    
    // 记录活动日志
    log_team_activity(
        &db.pool,
        &team_id,
        owner_id,
        "created",
        Some("team"),
        Some(&team_id),
        None,
    ).await?;
    
    Ok(Team {
        id: row.0,
        name: row.1,
        description: row.2,
        owner_id: row.3,
        max_members: row.4,
        member_count: 1,
        created_at: row.5,
        updated_at: row.6,
    })
}

/// 获取团队列表（用户参与的）
pub async fn list_user_teams(db: &Database, user_id: &str) -> Result<Vec<Team>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, Option<String>, String, i32, DateTime<Utc>, DateTime<Utc>, i32)>(
        r#"
        SELECT 
            t.id, t.name, t.description, t.owner_id, t.max_members, 
            t.created_at, t.updated_at,
            COUNT(tm.user_id) as member_count
        FROM teams t
        INNER JOIN team_members tm ON t.id = tm.team_id
        WHERE tm.user_id = $1
        GROUP BY t.id
        ORDER BY t.created_at DESC
        "#
    )
    .bind(user_id)
    .fetch_all(&db.pool)
    .await?;
    
    Ok(rows.into_iter().map(|row| Team {
        id: row.0,
        name: row.1,
        description: row.2,
        owner_id: row.3,
        max_members: row.4,
        member_count: row.7,
        created_at: row.5,
        updated_at: row.6,
    }).collect())
}

/// 获取团队详情
pub async fn get_team(db: &Database, team_id: &str) -> Result<Option<Team>, sqlx::Error> {
    let row = sqlx::query_as::<_, (String, String, Option<String>, String, i32, DateTime<Utc>, DateTime<Utc>, i32)>(
        r#"
        SELECT 
            t.id, t.name, t.description, t.owner_id, t.max_members, 
            t.created_at, t.updated_at,
            COUNT(tm.user_id) as member_count
        FROM teams t
        LEFT JOIN team_members tm ON t.id = tm.team_id
        WHERE t.id = $1
        GROUP BY t.id
        "#
    )
    .bind(team_id)
    .fetch_optional(&db.pool)
    .await?;
    
    Ok(row.map(|r| Team {
        id: r.0,
        name: r.1,
        description: r.2,
        owner_id: r.3,
        max_members: r.4,
        member_count: r.7,
        created_at: r.5,
        updated_at: r.6,
    }))
}

/// 获取团队成员列表
pub async fn list_team_members(db: &Database, team_id: &str) -> Result<Vec<TeamMember>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, DateTime<Utc>)>(
        r#"
        SELECT 
            tm.id, tm.team_id, tm.user_id,
            u.email as user_email,
            u.name as user_name,
            tm.role, tm.joined_at
        FROM team_members tm
        LEFT JOIN users u ON tm.user_id = u.id
        WHERE tm.team_id = $1
        ORDER BY tm.role, tm.joined_at
        "#
    )
    .bind(team_id)
    .fetch_all(&db.pool)
    .await?;
    
    Ok(rows.into_iter().map(|row| TeamMember {
        id: row.0,
        team_id: row.1,
        user_id: row.2,
        user_email: row.3,
        user_name: row.4,
        role: row.5,
        joined_at: row.6,
    }).collect())
}

/// 邀请成员加入团队
pub async fn invite_member(
    db: &Database,
    team_id: &str,
    inviter_id: &str,
    request: InviteMemberRequest,
) -> Result<TeamInvitation, sqlx::Error> {
    let invitation_id = Uuid::new_v4().to_string();
    let expires_at = Utc::now() + Duration::days(request.expires_in_days.unwrap_or(7));
    
    let row = sqlx::query_as::<_, (String, String, String, String, String, String, DateTime<Utc>, DateTime<Utc>)>(
        r#"
        INSERT INTO team_invitations (id, team_id, email, invited_by, role, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, team_id, email, invited_by, role, expires_at, created_at
        "#
    )
    .bind(&invitation_id)
    .bind(team_id)
    .bind(&request.email)
    .bind(inviter_id)
    .bind(request.role.as_deref().unwrap_or("member"))
    .bind(expires_at)
    .fetch_one(&db.pool)
    .await?;
    
    // 获取团队名称和邀请人名称
    let team_name: String = sqlx::query_scalar("SELECT name FROM teams WHERE id = $1")
        .bind(team_id)
        .fetch_one(&db.pool)
        .await?;
    
    let inviter_name: Option<String> = sqlx::query_scalar("SELECT name FROM users WHERE id = $1")
        .bind(inviter_id)
        .fetch_optional(&db.pool)
        .await?
        .flatten();
    
    Ok(TeamInvitation {
        id: row.0,
        team_id: row.1,
        team_name,
        email: row.2,
        invited_by: row.3,
        inviter_name,
        role: row.4,
        status: "pending".to_string(),
        expires_at: expires_at,
        created_at: row.6,
    })
}

/// 接受邀请
pub async fn accept_invitation(
    db: &Database,
    invitation_id: &str,
    user_id: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = db.pool.begin().await?;
    
    // 获取邀请信息
    let invitation = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT id, team_id, email, role FROM team_invitations WHERE id = $1 AND status = 'pending'"
    )
    .bind(invitation_id)
    .fetch_optional(&mut *tx)
    .await?;
    
    if let Some((_inv_id, team_id, email, role)) = invitation {
        // 验证邮箱是否匹配
        let user_email: String = sqlx::query_scalar("SELECT email FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;
        
        if user_email != email {
            return Err(sqlx::Error::Protocol("Email does not match".into()));
        }
        
        // 添加成员
        sqlx::query(
            "INSERT INTO team_members (team_id, user_id, role) VALUES ($1, $2, $3)"
        )
        .bind(&team_id)
        .bind(user_id)
        .bind(&role)
        .execute(&mut *tx)
        .await?;
        
        // 更新邀请状态
        sqlx::query("UPDATE team_invitations SET status = 'accepted' WHERE id = $1")
            .bind(invitation_id)
            .execute(&mut *tx)
            .await?;
        
        // 记录活动日志
        log_team_activity(
            &db.pool,
            &team_id,
            user_id,
            "joined",
            Some("team"),
            Some(&team_id),
            None,
        ).await?;
        
        tx.commit().await?;
        Ok(())
    } else {
        Err(sqlx::Error::Protocol("Invalid or expired invitation".into()))
    }
}

/// 移除团队成员
pub async fn remove_member(
    db: &Database,
    team_id: &str,
    member_id: &str,
    remover_id: &str,
) -> Result<(), sqlx::Error> {
    // 检查移除者权限
    let remover_role: String = sqlx::query_scalar(
        "SELECT role FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(remover_id)
    .fetch_one(&db.pool)
    .await?;
    
    if remover_role != "owner" && remover_role != "admin" {
        return Err(sqlx::Error::Protocol("Insufficient permissions".into()));
    }
    
    // 不能移除 owner
    let member_role: String = sqlx::query_scalar(
        "SELECT role FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(member_id)
    .fetch_one(&db.pool)
    .await?;
    
    if member_role == "owner" {
        return Err(sqlx::Error::Protocol("Cannot remove team owner".into()));
    }
    
    // 移除成员
    sqlx::query(
        "DELETE FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(member_id)
    .execute(&db.pool)
    .await?;
    
    // 记录活动日志
    log_team_activity(
        &db.pool,
        team_id,
        remover_id,
        "removed",
        Some("member"),
        Some(member_id),
        None,
    ).await?;
    
    Ok(())
}

// ========================================
// 资源锁函数
// ========================================

/// 获取资源锁
pub async fn acquire_resource_lock(
    db: &Database,
    user_id: &str,
    team_id: Option<&str>,
    request: AcquireLockRequest,
) -> Result<ResourceLock, sqlx::Error> {
    let lock_id = Uuid::new_v4().to_string();
    let duration = request.lock_duration_secs.unwrap_or(1800); // 默认 30 分钟
    let expires_at = Utc::now() + Duration::seconds(duration);
    
    // 先释放该资源的旧锁
    sqlx::query(
        "UPDATE resource_locks SET is_active = FALSE 
         WHERE resource_type = $1 AND resource_id = $2 AND is_active = TRUE"
    )
    .bind(&request.resource_type)
    .bind(&request.resource_id)
    .execute(&db.pool)
    .await?;
    
    let row = sqlx::query_as::<_, (String, String, String, String, Option<String>, DateTime<Utc>, DateTime<Utc>, bool)>(
        r#"
        INSERT INTO resource_locks (id, resource_type, resource_id, user_id, team_id, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, resource_type, resource_id, user_id, team_id, locked_at, expires_at, is_active
        "#
    )
    .bind(&lock_id)
    .bind(&request.resource_type)
    .bind(&request.resource_id)
    .bind(user_id)
    .bind(team_id)
    .bind(expires_at)
    .fetch_one(&db.pool)
    .await?;
    
    let user_email: Option<String> = sqlx::query_scalar("SELECT email FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&db.pool)
        .await?
        .flatten();
    
    Ok(ResourceLock {
        id: row.0,
        resource_type: row.1,
        resource_id: row.2,
        user_id: row.3,
        user_email,
        team_id: row.4,
        locked_at: row.5,
        expires_at: expires_at,
        is_active: true,
    })
}

/// 释放资源锁
pub async fn release_resource_lock(
    db: &Database,
    lock_id: &str,
    user_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE resource_locks SET is_active = FALSE 
         WHERE id = $1 AND user_id = $2"
    )
    .bind(lock_id)
    .bind(user_id)
    .execute(&db.pool)
    .await?;
    
    Ok(())
}

/// 检查资源是否被锁定
pub async fn is_resource_locked(
    db: &Database,
    resource_type: &str,
    resource_id: &str,
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*) FROM resource_locks 
           WHERE resource_type = $1 AND resource_id = $2 
           AND is_active = TRUE AND expires_at > NOW()"#
    )
    .bind(resource_type)
    .bind(resource_id)
    .fetch_one(&db.pool)
    .await?;
    
    Ok(count > 0)
}

/// 获取资源的当前锁
pub async fn get_resource_lock(
    db: &Database,
    resource_type: &str,
    resource_id: &str,
) -> Result<Option<ResourceLock>, sqlx::Error> {
    let row = sqlx::query_as::<_, (String, String, String, String, Option<String>, Option<String>, DateTime<Utc>, DateTime<Utc>, bool)>(
        r#"
        SELECT rl.id, rl.resource_type, rl.resource_id, rl.user_id, 
               u.email as user_email, rl.team_id, 
               rl.locked_at, rl.expires_at, rl.is_active
        FROM resource_locks rl
        LEFT JOIN users u ON rl.user_id = u.id
        WHERE rl.resource_type = $1 AND rl.resource_id = $2 
          AND rl.is_active = TRUE AND rl.expires_at > NOW()
        ORDER BY rl.locked_at DESC
        LIMIT 1
        "#
    )
    .bind(resource_type)
    .bind(resource_id)
    .fetch_optional(&db.pool)
    .await?;
    
    Ok(row.map(|r| ResourceLock {
        id: r.0,
        resource_type: r.1,
        resource_id: r.2,
        user_id: r.3,
        user_email: r.4,
        team_id: r.5,
        locked_at: r.6,
        expires_at: r.7,
        is_active: r.8,
    }))
}

// ========================================
// 团队活动日志函数
// ========================================

/// 记录团队活动
pub async fn log_team_activity(
    pool: &sqlx::PgPool,
    team_id: &str,
    user_id: &str,
    action: &str,
    resource_type: Option<&str>,
    resource_id: Option<&str>,
    metadata: Option<serde_json::Value>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"INSERT INTO team_activities (team_id, user_id, action, resource_type, resource_id, metadata)
           VALUES ($1, $2, $3, $4, $5, $6)"#
    )
    .bind(team_id)
    .bind(user_id)
    .bind(action)
    .bind(resource_type)
    .bind(resource_id)
    .bind(metadata)
    .execute(pool)
    .await?;
    
    Ok(())
}

/// 获取团队活动历史
pub async fn get_team_activities(
    db: &Database,
    team_id: &str,
    limit: i32,
) -> Result<Vec<TeamActivity>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, String, Option<String>, String, Option<String>, Option<String>, Option<serde_json::Value>, DateTime<Utc>)>(
        r#"
        SELECT 
            ta.id, ta.team_id, ta.user_id,
            u.name as user_name,
            ta.action, ta.resource_type, ta.resource_id,
            ta.metadata, ta.created_at
        FROM team_activities ta
        LEFT JOIN users u ON ta.user_id = u.id
        WHERE ta.team_id = $1
        ORDER BY ta.created_at DESC
        LIMIT $2
        "#
    )
    .bind(team_id)
    .bind(limit)
    .fetch_all(&db.pool)
    .await?;
    
    Ok(rows.into_iter().map(|row| TeamActivity {
        id: row.0,
        team_id: row.1,
        user_id: row.2,
        user_name: row.3,
        action: row.4,
        resource_type: row.5,
        resource_id: row.6,
        metadata: row.7,
        created_at: row.8,
    }).collect())
}
