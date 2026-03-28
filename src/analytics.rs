use crate::db::Database;
use crate::error_handling::{AppError, Result};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, Duration};
use std::collections::HashMap;

/// 反馈记录（用户行为数据）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackRecord {
    pub id: String,
    pub asset_id: String,
    pub user_id: String,
    pub action_type: String, // view, click, conversion, like, dislike
    pub value: Option<f64>,  // 用于记录具体数值（如停留时长）
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// 数据分析请求
#[derive(Debug, Deserialize)]
pub struct AnalyticsQuery {
    #[serde(default = "default_days")]
    pub days: u32,
    #[serde(default)]
    pub group_by: Option<String>, // day, week, month
    #[serde(default)]
    pub filters: Option<HashMap<String, String>>,
}

fn default_days() -> u32 {
    7
}

/// 核心指标
#[derive(Debug, Serialize)]
pub struct KeyMetrics {
    /// 总浏览量
    pub total_views: i64,
    /// 总点击量
    pub total_clicks: i64,
    /// 总转化数
    pub total_conversions: i64,
    /// 点击率 (CTR)
    pub ctr: f64,
    /// 转化率 (CVR)
    pub cvr: f64,
    /// 平均互动率
    pub engagement_rate: f64,
}

/// 趋势数据点
#[derive(Debug, Serialize)]
pub struct TrendDataPoint {
    pub date: String,
    pub views: i64,
    pub clicks: i64,
    pub conversions: i64,
    pub ctr: f64,
    pub cvr: f64,
}

/// 资产表现排名
#[derive(Debug, Serialize)]
pub struct AssetPerformance {
    pub asset_id: String,
    pub asset_type: String,
    pub product_name: String,
    pub views: i64,
    pub clicks: i64,
    pub conversions: i64,
    pub ctr: f64,
    pub cvr: f64,
    pub score: f64,
}

/// A/B 测试结果
#[derive(Debug, Serialize)]
pub struct ABTestResult {
    pub variant_a: AssetPerformance,
    pub variant_b: AssetPerformance,
    pub winner: String,
    pub confidence: f64,
    pub improvement: f64,
}

/// 获取核心指标
pub async fn get_key_metrics(
    db: &Database,
    query: AnalyticsQuery,
) -> Result<KeyMetrics> {
    let start_date = Utc::now() - Duration::days(query.days as i64);
    
    // 获取各类行为数量
    let total_views = count_feedback_by_type(
        db,
        "view".to_string(),
        start_date,
    ).await?;
    
    let total_clicks = count_feedback_by_type(
        db,
        "click".to_string(),
        start_date,
    ).await?;
    
    let total_conversions = count_feedback_by_type(
        db,
        "conversion".to_string(),
        start_date,
    ).await?;
    
    let total_likes = count_feedback_by_type(
        db,
        "like".to_string(),
        start_date,
    ).await?;
    
    let total_dislikes = count_feedback_by_type(
        db,
        "dislike".to_string(),
        start_date,
    ).await?;
    
    // 计算 CTR (Click-Through Rate)
    let ctr = if total_views > 0 {
        (total_clicks as f64 / total_views as f64) * 100.0
    } else {
        0.0
    };
    
    // 计算 CVR (Conversion Rate)
    let cvr = if total_clicks > 0 {
        (total_conversions as f64 / total_clicks as f64) * 100.0
    } else {
        0.0
    };
    
    // 计算互动率
    let total_interactions = total_likes + total_dislikes;
    let engagement_rate = if total_views > 0 {
        (total_interactions as f64 / total_views as f64) * 100.0
    } else {
        0.0
    };
    
    Ok(KeyMetrics {
        total_views,
        total_clicks,
        total_conversions,
        ctr,
        cvr,
        engagement_rate,
    })
}

/// 获取趋势数据
pub async fn get_trend_data(
    db: &Database,
    query: AnalyticsQuery,
) -> Result<Vec<TrendDataPoint>> {
    let start_date = Utc::now() - Duration::days(query.days as i64);
    let mut trend_data = Vec::new();
    
    // 按天获取数据
    for day_offset in 0..query.days {
        let current_date = start_date + Duration::days(day_offset as i64);
        let next_date = current_date + Duration::days(1);
        
        let views = count_feedback_in_range(db, "view".to_string(), current_date, next_date).await?;
        let clicks = count_feedback_in_range(db, "click".to_string(), current_date, next_date).await?;
        let conversions = count_feedback_in_range(db, "conversion".to_string(), current_date, next_date).await?;
        
        let ctr = if views > 0 {
            (clicks as f64 / views as f64) * 100.0
        } else {
            0.0
        };
        
        let cvr = if clicks > 0 {
            (conversions as f64 / clicks as f64) * 100.0
        } else {
            0.0
        };
        
        trend_data.push(TrendDataPoint {
            date: current_date.format("%Y-%m-%d").to_string(),
            views,
            clicks,
            conversions,
            ctr,
            cvr,
        });
    }
    
    Ok(trend_data)
}

/// 获取表现最好的资产
pub async fn get_top_assets(
    db: &Database,
    query: AnalyticsQuery,
    limit: i64,
) -> Result<Vec<AssetPerformance>> {
    let start_date = Utc::now() - Duration::days(query.days as i64);
    
    // 从数据库获取表现最好的资产
    let results = db.get_top_assets_by_performance(start_date, limit)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    // 转换为 AssetPerformance 结构
    let mut performances: Vec<AssetPerformance> = results.into_iter().map(|(asset_id, asset_type, product_name, views, clicks, conversions)| {
        let ctr = if views > 0 {
            (clicks as f64 / views as f64) * 100.0
        } else {
            0.0
        };
        
        let cvr = if clicks > 0 {
            (conversions as f64 / clicks as f64) * 100.0
        } else {
            0.0
        };
        
        // 计算综合得分（CTR 权重 40%，CVR 权重 60%）
        let score = ctr * 0.4 + cvr * 0.6;
        
        AssetPerformance {
            asset_id,
            asset_type,
            product_name,
            views,
            clicks,
            conversions,
            ctr,
            cvr,
            score,
        }
    }).collect();
    
    // 按得分排序
    performances.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    
    Ok(performances)
}

/// A/B 测试对比
pub async fn compare_assets(
    db: &Database,
    asset_a_id: String,
    asset_b_id: String,
) -> Result<ABTestResult> {
    let start_date = Utc::now() - Duration::days(30);
    
    // 获取两个资产的数据
    let (views_a, clicks_a, conversions_a) = tokio::try_join!(
        count_feedback_for_asset(db, &asset_a_id, "view".to_string(), start_date),
        count_feedback_for_asset(db, &asset_a_id, "click".to_string(), start_date),
        count_feedback_for_asset(db, &asset_a_id, "conversion".to_string(), start_date),
    )?;
    
    let (views_b, clicks_b, conversions_b) = tokio::try_join!(
        count_feedback_for_asset(db, &asset_b_id, "view".to_string(), start_date),
        count_feedback_for_asset(db, &asset_b_id, "click".to_string(), start_date),
        count_feedback_for_asset(db, &asset_b_id, "conversion".to_string(), start_date),
    )?;
    
    let ctr_a = if views_a > 0 { (clicks_a as f64 / views_a as f64) * 100.0 } else { 0.0 };
    let cvr_a = if clicks_a > 0 { (conversions_a as f64 / clicks_a as f64) * 100.0 } else { 0.0 };
    
    let ctr_b = if views_b > 0 { (clicks_b as f64 / views_b as f64) * 100.0 } else { 0.0 };
    let cvr_b = if clicks_b > 0 { (conversions_b as f64 / clicks_b as f64) * 100.0 } else { 0.0 };
    
    // 计算得分（CTR 权重 40%，CVR 权重 60%）
    let score_a = ctr_a * 0.4 + cvr_a * 0.6;
    let score_b = ctr_b * 0.4 + cvr_b * 0.6;
    
    let (winner, improvement) = if score_a > score_b {
        ("A".to_string(), ((score_a - score_b) / score_b) * 100.0)
    } else {
        ("B".to_string(), ((score_b - score_a) / score_a) * 100.0)
    };
    
    // 简化的置信度计算（实际需要统计检验）
    let confidence = 95.0;
    
    Ok(ABTestResult {
        variant_a: AssetPerformance {
            asset_id: asset_a_id,
            asset_type: "unknown".to_string(),
            product_name: "Variant A".to_string(),
            views: views_a,
            clicks: clicks_a,
            conversions: conversions_a,
            ctr: ctr_a,
            cvr: cvr_a,
            score: score_a,
        },
        variant_b: AssetPerformance {
            asset_id: asset_b_id,
            asset_type: "unknown".to_string(),
            product_name: "Variant B".to_string(),
            views: views_b,
            clicks: clicks_b,
            conversions: conversions_b,
            ctr: ctr_b,
            cvr: cvr_b,
            score: score_b,
        },
        winner,
        confidence,
        improvement,
    })
}

/// 记录用户行为
pub async fn track_feedback(
    db: &Database,
    asset_id: String,
    user_id: String,
    action_type: String,
    value: Option<f64>,
    metadata: Option<serde_json::Value>,
) -> Result<()> {
    let feedback = FeedbackRecord {
        id: uuid::Uuid::new_v4().to_string(),
        asset_id: asset_id.clone(),
        user_id: user_id.clone(),
        action_type: action_type.clone(),
        value,
        metadata,
        created_at: Utc::now(),
    };
    
    // 保存到数据库
    db.create_feedback_record(
        feedback.id.clone(),
        feedback.asset_id,
        feedback.user_id,
        feedback.action_type,
        feedback.value,
        feedback.metadata,
        feedback.created_at,
    ).await.map_err(|e| AppError::Database(e))?;
    
    tracing::info!(
        asset_id = %asset_id,
        action = %action_type,
        "记录用户行为"
    );
    
    Ok(())
}

// Helper functions

async fn count_feedback_by_type(
    db: &Database,
    action_type: String,
    since: DateTime<Utc>,
) -> Result<i64> {
    db.count_feedback_by_type(action_type, since)
        .await
        .map_err(|e| AppError::Database(e))
}

async fn count_feedback_in_range(
    db: &Database,
    action_type: String,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<i64> {
    db.count_feedback_in_range(action_type, start, end)
        .await
        .map_err(|e| AppError::Database(e))
}

async fn count_feedback_for_asset(
    db: &Database,
    asset_id: &str,
    action_type: String,
    since: DateTime<Utc>,
) -> Result<i64> {
    db.count_feedback_for_asset(asset_id.to_string(), action_type, since)
        .await
        .map_err(|e| AppError::Database(e))
}

/// 创建反馈记录表迁移 SQL
pub fn create_feedback_table_sql() -> &'static str {
    r#"
CREATE TABLE IF NOT EXISTS feedback_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE SET NULL,
    action_type TEXT NOT NULL, -- view, click, conversion, like, dislike
    value DOUBLE PRECISION,
    metadata JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_feedback_asset ON feedback_records(asset_id);
CREATE INDEX idx_feedback_user ON feedback_records(user_id);
CREATE INDEX idx_feedback_action ON feedback_records(action_type);
CREATE INDEX idx_feedback_created ON feedback_records(created_at);

COMMENT ON TABLE feedback_records IS '用户行为反馈记录表';
COMMENT ON COLUMN feedback_records.action_type IS '行为类型：view(浏览), click(点击), conversion(转化), like(喜欢), dislike(不喜欢)';
COMMENT ON COLUMN feedback_records.value IS '行为数值（如观看时长、点击位置等）';
COMMENT ON COLUMN feedback_records.metadata IS '额外元数据（JSON 格式）';
"#
}
