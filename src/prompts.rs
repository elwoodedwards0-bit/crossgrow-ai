use crate::db::{Database, Product};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct PromptTemplate {
    pub id: String,
    pub name: String,
    pub content: String,
    pub platform: String,
    pub locale: String,
    pub status: String,
}

#[derive(Serialize, Deserialize)]
pub struct GeneratePromptRequest {
    pub product_id: String,
    pub prompt_type: String,
    pub platform: String,
    pub locale: String,
    pub style: String,
}

#[derive(Serialize, Deserialize)]
pub struct GeneratedPrompt {
    pub id: String,
    pub product_id: String,
    pub prompt_type: String,
    pub platform: String,
    pub locale: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct PromptTemplateDb {
    pub id: Uuid,
    pub name: String,
    pub content: String,
    pub platform: String,
    pub locale: String,
    pub status: String,
    pub created_at: String,
}

pub async fn generate_prompt(db: &Database, request: GeneratePromptRequest) -> Result<GeneratedPrompt, String> {
    // 获取商品信息
    let product_uuid = Uuid::parse_str(&request.product_id).map_err(|e| e.to_string())?;
    let product = db.get_product(product_uuid)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Product not found".to_string())?;
    
    // 根据prompt类型生成不同的prompt
    let prompt_content = match request.prompt_type.as_str() {
        "image" => generate_image_prompt(&product, &request),
        "video" => generate_video_prompt(&product, &request),
        "copy" => generate_copy_prompt(&product, &request),
        "localize" => generate_localize_prompt(&product, &request),
        "platform" => generate_platform_prompt(&product, &request),
        _ => return Err("Unsupported prompt type".to_string()),
    };
    
    // 保存生成的prompt
    let prompt = GeneratedPrompt {
        id: uuid::Uuid::new_v4().to_string(),
        product_id: request.product_id,
        prompt_type: request.prompt_type,
        platform: request.platform,
        locale: request.locale,
        content: prompt_content,
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    
    // 保存到数据库
    let create_prompt = crate::db::CreateGeneratedPrompt {
        product_id: prompt.product_id.clone(),
        prompt_type: prompt.prompt_type.clone(),
        platform: prompt.platform.clone(),
        locale: prompt.locale.clone(),
        content: prompt.content.clone(),
        status: "active".to_string(),
    };
    
    db.create_generated_prompt(&create_prompt).await
        .map_err(|e| e.to_string())?;
    
    Ok(prompt)
}

fn generate_image_prompt(product: &Product, request: &GeneratePromptRequest) -> String {
    format!(
        "请为以下商品生成一张高转化电商主图：\n\
        商品：{}\n\
        类目：{}\n\
        卖点：{}\n\
        目标市场：{}\n\
        风格：{}\n\
        要求：白底或浅色背景，突出主体，高清，商业摄影感，适合电商平台主图，构图干净，真实质感，避免夸张失真。",
        product.name,
        product.category,
        product.sell_points,
        request.locale,
        request.style
    )
}

fn generate_video_prompt(product: &Product, request: &GeneratePromptRequest) -> String {
    format!(
        "请为以下商品生成一个 15 秒广告视频：\n\
        商品：{}\n\
        卖点：{}\n\
        目标市场：{}\n\
        人群：{}\n\
        风格：{}\n\
        要求：\n\
        0-3 秒：强 Hook\n\
        3-8 秒：使用场景\n\
        8-13 秒：卖点强化\n\
        13-15 秒：CTA\n\
        镜头节奏快，适合 TikTok/Reels 广告。",
        product.name,
        product.sell_points,
        request.locale,
        "tech_savvy_consumers",
        request.style
    )
}

fn generate_copy_prompt(product: &Product, request: &GeneratePromptRequest) -> String {
    format!(
        "请为以下商品生成广告文案：\n\
        商品：{}\n\
        卖点：{}\n\
        目标市场：{}\n\
        风格：{}\n\
        要求：短、强、有钩子，适合广告投放。",
        product.name,
        product.sell_points,
        request.locale,
        request.style
    )
}

fn generate_localize_prompt(product: &Product, request: &GeneratePromptRequest) -> String {
    format!(
        "请将以下广告文案本地化为{}市场风格：\n\
        原文：{}\n\
        要求：简洁、有力量、符合{}消费者表达习惯，突出功能与体验。",
        request.locale,
        product.sell_points,
        request.locale
    )
}

fn generate_platform_prompt(product: &Product, request: &GeneratePromptRequest) -> String {
    format!(
        "请为以下商品，为{}平台生成适配策略：\n\
        商品：{}\n\
        卖点：{}\n\
        要求：说明不同平台的创意重点、文案风格与画面风格。",
        request.platform,
        product.name,
        product.sell_points
    )
}

pub async fn list_prompt_templates(db: &Database) -> Result<Vec<PromptTemplate>, String> {
    let templates = db.list_prompt_templates()
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(templates.into_iter().map(|t| PromptTemplate {
        id: t.id.to_string(),
        name: t.name,
        content: t.content,
        platform: t.platform.unwrap_or_default(),
        locale: t.locale.unwrap_or_default(),
        status: t.status,
    }).collect())
}