use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::sync::Arc;
use chrono::{DateTime, Utc};

use crate::db::Database;

/// 资产版本
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AssetVersion {
    pub id: String,
    pub asset_id: String,
    pub version_number: i32,
    pub file_url: String,
    pub file_size: i64,
    pub format: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_description: Option<String>,
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub is_current: bool,
}

/// 创建版本请求
#[derive(Debug, Deserialize)]
pub struct CreateVersionRequest {
    pub file_url: String,
    pub file_size: i64,
    pub format: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_description: Option<String>,
}

/// 回滚请求
#[derive(Debug, Deserialize)]
pub struct RollbackRequest {
    pub target_version_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// 版本对比结果
#[derive(Debug, Serialize)]
pub struct VersionComparison {
    pub version_1: AssetVersion,
    pub version_2: AssetVersion,
    pub differences: serde_json::Value,
}

/// 获取资产的所有版本
pub async fn get_asset_versions(
    State(db): State<Arc<Database>>,
    Path(asset_id): Path<String>,
) -> Result<Json<Vec<AssetVersion>>, (String, String)> {
    let versions = sqlx::query_as::<_, AssetVersion>(
        r#"
        SELECT 
            id::text,
            asset_id::text,
            version_number,
            file_url,
            file_size,
            format,
            width,
            height,
            change_description,
            created_by::text as created_by,
            created_at,
            is_current
        FROM asset_versions
        WHERE asset_id = $1
        ORDER BY version_number DESC
        "#,
    )
    .bind(&asset_id)
    .fetch_all(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    Ok(Json(versions))
}

/// 创建新版本
pub async fn create_asset_version(
    State(db): State<Arc<Database>>,
    Path(asset_id): Path<String>,
    Json(request): Json<CreateVersionRequest>,
) -> Result<Json<AssetVersion>, (String, String)> {
    // 获取当前最大版本号
    let max_version: Option<i32> = sqlx::query_scalar(
        "SELECT MAX(version_number) FROM asset_versions WHERE asset_id = $1",
    )
    .bind(&asset_id)
    .fetch_one(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    let new_version_number = max_version.map_or(1, |v| v + 1);

    // 将旧版本设置为非当前
    sqlx::query(
        "UPDATE asset_versions SET is_current = FALSE WHERE asset_id = $1",
    )
    .bind(&asset_id)
    .execute(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    // 创建新版本（标记为当前）
    let version = sqlx::query_as::<_, AssetVersion>(
        r#"
        INSERT INTO asset_versions (
            asset_id,
            version_number,
            file_url,
            file_size,
            format,
            width,
            height,
            change_description,
            is_current
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, TRUE)
        RETURNING 
            id::text,
            asset_id::text,
            version_number,
            file_url,
            file_size,
            format,
            width,
            height,
            change_description,
            created_by::text as created_by,
            created_at,
            is_current
        "#,
    )
    .bind(&asset_id)
    .bind(new_version_number)
    .bind(&request.file_url)
    .bind(request.file_size)
    .bind(&request.format)
    .bind(request.width)
    .bind(request.height)
    .bind(&request.change_description)
    .fetch_one(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    Ok(Json(version))
}

/// 回滚到指定版本
pub async fn rollback_to_version(
    State(db): State<Arc<Database>>,
    Path((asset_id, version_id)): Path<(String, String)>,
    Json(request): Json<RollbackRequest>,
) -> Result<Json<AssetVersion>, (String, String)> {
    // 验证版本属于该资产
    let target_version: Option<AssetVersion> = sqlx::query_as(
        "SELECT * FROM asset_versions WHERE id = $1 AND asset_id = $2",
    )
    .bind(&version_id)
    .bind(&asset_id)
    .fetch_optional(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    let _target_version = target_version
        .ok_or_else(|| ("未找到版本".to_string(), format!("版本 {} 不存在", version_id)))?;

    // 获取当前版本
    let current_version: Option<AssetVersion> = sqlx::query_as(
        "SELECT * FROM asset_versions WHERE asset_id = $1 AND is_current = TRUE",
    )
    .bind(&asset_id)
    .fetch_optional(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    if let Some(current) = current_version {
        // 记录回滚历史
        let _ = sqlx::query(
            r#"
            INSERT INTO rollback_records (
                asset_id,
                from_version_id,
                to_version_id,
                reason
            ) VALUES ($1, $2, $3, $4)
            "#,
        )
        .bind(&asset_id)
        .bind(&current.id)
        .bind(&version_id)
        .bind(&request.reason)
        .execute(&db.pool)
        .await;
    }

    // 更新版本状态
    sqlx::query(
        "UPDATE asset_versions SET is_current = FALSE WHERE asset_id = $1",
    )
    .bind(&asset_id)
    .execute(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    sqlx::query(
        "UPDATE asset_versions SET is_current = TRUE WHERE id = $1",
    )
    .bind(&version_id)
    .execute(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    // 返回目标版本
    let updated_version: AssetVersion = sqlx::query_as(
        r#"
        SELECT 
            id::text,
            asset_id::text,
            version_number,
            file_url,
            file_size,
            format,
            width,
            height,
            change_description,
            created_by::text as created_by,
            created_at,
            is_current
        FROM asset_versions
        WHERE id = $1
        "#,
    )
    .bind(&version_id)
    .fetch_one(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    Ok(Json(updated_version))
}

/// 对比两个版本
pub async fn compare_versions(
    State(db): State<Arc<Database>>,
    Path((version_1_id, version_2_id)): Path<(String, String)>,
) -> Result<Json<VersionComparison>, (String, String)> {
    // 获取两个版本的详细信息
    let version_1: AssetVersion = sqlx::query_as(
        r#"
        SELECT 
            id::text,
            asset_id::text,
            version_number,
            file_url,
            file_size,
            format,
            width,
            height,
            change_description,
            created_by::text as created_by,
            created_at,
            is_current
        FROM asset_versions
        WHERE id = $1
        "#,
    )
    .bind(&version_1_id)
    .fetch_one(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    let version_2: AssetVersion = sqlx::query_as(
        r#"
        SELECT 
            id::text,
            asset_id::text,
            version_number,
            file_url,
            file_size,
            format,
            width,
            height,
            change_description,
            created_by::text as created_by,
            created_at,
            is_current
        FROM asset_versions
        WHERE id = $2
        "#,
    )
    .bind(&version_2_id)
    .fetch_one(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    // 计算差异
    let time_gap_hours = {
        let diff = version_2.created_at.signed_duration_since(version_1.created_at);
        diff.num_hours()
    };
    
    let differences = serde_json::json!({
        "file_size_diff": version_2.file_size - version_1.file_size,
        "format_changed": version_1.format != version_2.format,
        "dimensions_changed": version_1.width != version_2.width || version_1.height != version_2.height,
        "version_gap": version_2.version_number - version_1.version_number,
        "time_gap_hours": time_gap_hours
    });

    Ok(Json(VersionComparison {
        version_1,
        version_2,
        differences,
    }))
}

/// 删除版本
pub async fn delete_asset_version(
    State(db): State<Arc<Database>>,
    Path((asset_id, version_id)): Path<(String, String)>,
) -> Result<(), (String, String)> {
    // 检查是否是最后一个版本
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM asset_versions WHERE asset_id = $1",
    )
    .bind(&asset_id)
    .fetch_one(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    if count <= 1 {
        return Err(("验证错误".to_string(), "不能删除最后一个版本".to_string()));
    }

    // 检查是否要删除当前版本
    let is_current: bool = sqlx::query_scalar(
        "SELECT is_current FROM asset_versions WHERE id = $1 AND asset_id = $2",
    )
    .bind(&version_id)
    .bind(&asset_id)
    .fetch_one(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    if is_current {
        return Err(("验证错误".to_string(), "不能删除当前版本，请先回滚到其他版本".to_string()));
    }

    // 删除版本
    sqlx::query(
        "DELETE FROM asset_versions WHERE id = $1 AND asset_id = $2",
    )
    .bind(&version_id)
    .bind(&asset_id)
    .execute(&db.pool)
    .await
    .map_err(|e| ("数据库错误".to_string(), e.to_string()))?;

    Ok(())
}
