use serde::{Deserialize, Serialize};
use std::error::Error;

/// 商品理解输出结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductUnderstanding {
    pub category: String,
    pub sub_category: String,
    pub audience: String,
    pub use_scene: String,
    pub price_level: String,
    pub visual_style: String,
    pub platform_priority: Vec<String>,
    pub risk_notes: String,
}

/// 商品理解引擎 Trait
#[async_trait::async_trait]
pub trait UnderstandingEngine {
    async fn understand(&self, product_info: ProductInfo) -> Result<ProductUnderstanding, Box<dyn Error>>;
}

/// 商品输入信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductInfo {
    pub name: String,
    pub category: String,
    pub sell_points: Vec<String>,
    pub market: String,
    pub language: String,
    pub price: Option<f64>,
}

/// LLM 商品理解引擎（使用 OpenAI 或其他 LLM）
pub struct LLMUnderstandingEngine {
    api_key: String,
    api_endpoint: String,
}

impl LLMUnderstandingEngine {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            api_endpoint: "https://api.openai.com/v1/chat/completions".to_string(),
        }
    }

    pub fn with_endpoint(api_key: String, api_endpoint: String) -> Self {
        Self {
            api_key,
            api_endpoint,
        }
    }

    async fn call_llm(&self, prompt: String) -> Result<String, Box<dyn Error>> {
        let client = reqwest::Client::new();
        
        let request_body = serde_json::json!({
            "model": "gpt-4o-mini",
            "messages": [
                {
                    "role": "system",
                    "content": "你是一个跨境电商创意策略专家。请分析商品并输出结构化 JSON 结果。"
                },
                {
                    "role": "user",
                    "content": prompt
                }
            ],
            "temperature": 0.7,
            "max_tokens": 1000
        });

        let response = client
            .post(&self.api_endpoint)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request_body)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(format!("LLM API request failed: {}", error_text).into());
        }

        let response_json: serde_json::Value = response.json().await?;
        let content = response_json["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("Invalid LLM response format")?;

        Ok(content.to_string())
    }
}

#[async_trait::async_trait]
impl UnderstandingEngine for LLMUnderstandingEngine {
    async fn understand(&self, product_info: ProductInfo) -> Result<ProductUnderstanding, Box<dyn Error>> {
        let prompt = format!(
            r#"请分析以下商品并输出结构化 JSON 结果：

商品名称：{}
类目：{}
卖点：{}
目标市场：{}
语言：{}
价格：{}

请输出 JSON，字段包括：
- category: 商品类目
- sub_category: 商品子类目
- audience: 目标人群
- use_scene: 使用场景
- price_level: 价格等级 (high/medium/low)
- visual_style: 视觉风格
- platform_priority: 适合的平台列表（按优先级排序）
- risk_notes: 风险注意事项

只输出 JSON，不要其他内容。"#,
            product_info.name,
            product_info.category,
            product_info.sell_points.join(", "),
            product_info.market,
            product_info.language,
            product_info.price.map(|p| p.to_string()).unwrap_or_else(|| "未指定".to_string())
        );

        let llm_response = self.call_llm(prompt).await?;
        
        // 解析 LLM 返回的 JSON
        let understanding: ProductUnderstanding = serde_json::from_str(&llm_response)?;
        
        Ok(understanding)
    }
}

/// Mock 商品理解引擎（用于开发测试）
pub struct MockUnderstandingEngine;

#[async_trait::async_trait]
impl UnderstandingEngine for MockUnderstandingEngine {
    async fn understand(&self, product_info: ProductInfo) -> Result<ProductUnderstanding, Box<dyn Error>> {
        // 基于规则生成简单的理解
        let understanding = ProductUnderstanding {
            category: product_info.category.clone(),
            sub_category: match product_info.category.as_str() {
                "electronics" => "audio_devices".to_string(),
                "clothing" => "apparel".to_string(),
                "home" => "home_decor".to_string(),
                _ => "other".to_string(),
            },
            audience: match product_info.market.as_str() {
                "US" => "american_middle_class".to_string(),
                "EU" => "european_professionals".to_string(),
                "JP" => "japanese_minimalists".to_string(),
                _ => "general_consumers".to_string(),
            },
            use_scene: "daily_use".to_string(),
            price_level: if let Some(price) = product_info.price {
                if price > 100.0 {
                    "high".to_string()
                } else if price < 30.0 {
                    "low".to_string()
                } else {
                    "medium".to_string()
                }
            } else {
                "medium".to_string()
            },
            visual_style: "modern_clean".to_string(),
            platform_priority: vec!["tiktok".to_string(), "amazon".to_string(), "shopify".to_string()],
            risk_notes: "check_product_compatibility".to_string(),
        };

        Ok(understanding)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_understanding_engine() {
        let engine = MockUnderstandingEngine;
        let product_info = ProductInfo {
            name: "Wireless Earbuds".to_string(),
            category: "electronics".to_string(),
            sell_points: vec!["noise cancelling".to_string(), "long battery".to_string()],
            market: "US".to_string(),
            language: "en".to_string(),
            price: Some(79.99),
        };

        let result = engine.understand(product_info).await.unwrap();
        
        assert_eq!(result.category, "electronics");
        assert_eq!(result.sub_category, "audio_devices");
        assert_eq!(result.price_level, "medium");
    }
}
