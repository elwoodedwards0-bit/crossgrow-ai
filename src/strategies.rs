use crate::db::{Database, GenerateStrategyRequest as DbGenerateStrategyRequest};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct ProductUnderstanding {
    pub category: String,
    pub sub_category: String,
    pub audience: String,
    pub use_scene: String,
    pub price_level: String,
    pub visual_style: String,
    pub platform_priority: String,
    pub risk_notes: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreativeStrategy {
    pub id: String,
    pub product_id: String,
    pub hook: String,
    pub core_message: String,
    pub scene_plan: String,
    pub shot_plan: String,
    pub emotion_tone: String,
    pub cta: String,
    pub score: i32,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
pub struct GenerateStrategyRequest {
    pub product_id: String,
}

pub async fn generate_product_understanding(db: &Database, product_id: String) -> Result<ProductUnderstanding, String> {
    let product_uuid = Uuid::parse_str(&product_id).map_err(|e| e.to_string())?;
    
    let understanding = db.generate_product_understanding(product_uuid)
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(ProductUnderstanding {
        category: understanding.category,
        sub_category: understanding.sub_category,
        audience: understanding.audience,
        use_scene: understanding.use_scene,
        price_level: understanding.price_level,
        visual_style: understanding.visual_style,
        platform_priority: understanding.platform_priority,
        risk_notes: understanding.risk_notes,
    })
}

pub async fn generate_strategy(db: &Database, request: GenerateStrategyRequest) -> Result<Vec<CreativeStrategy>, String> {
    // 首先获取商品理解
    let _understanding = generate_product_understanding(db, request.product_id.clone()).await?;
    
    // 解析 product_id 为 Uuid
    let product_uuid = Uuid::parse_str(&request.product_id).map_err(|e| e.to_string())?;
    
    // 使用 db.rs 中的方法生成多个策略
    let db_request = DbGenerateStrategyRequest {
        product_id: product_uuid,
    };
    
    let strategies = db.create_multiple_creative_strategies(db_request)
        .await
        .map_err(|e| e.to_string())?;
    
    // 转换为 API 层的 CreativeStrategy 类型
    Ok(strategies.into_iter().map(|s| CreativeStrategy {
        id: s.id.to_string(),
        product_id: s.product_id.to_string(),
        hook: s.hook,
        core_message: s.core_message,
        scene_plan: s.scene_plan,
        shot_plan: s.shot_plan,
        emotion_tone: s.emotion_tone,
        cta: s.cta,
        score: s.score,
        created_at: s.created_at,
    }).collect())
}

pub async fn get_strategies_for_product(db: &Database, product_id: String) -> Result<Vec<CreativeStrategy>, String> {
    let product_uuid = Uuid::parse_str(&product_id).map_err(|e| e.to_string())?;
    
    let strategies = db.get_strategies_for_product(product_uuid)
        .await
        .map_err(|e| e.to_string())?;

    Ok(strategies.into_iter().map(|s| CreativeStrategy {
        id: s.id.to_string(),
        product_id: s.product_id.to_string(),
        hook: s.hook,
        core_message: s.core_message,
        scene_plan: s.scene_plan,
        shot_plan: s.shot_plan,
        emotion_tone: s.emotion_tone,
        cta: s.cta,
        score: s.score,
        created_at: s.created_at,
    }).collect())
}