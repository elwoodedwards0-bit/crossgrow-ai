use crate::error_handling::{AppError, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::env;
use tracing::{info, warn, error};

/// Claid.ai 配置
#[derive(Debug, Clone)]
pub struct ClaidConfig {
    pub api_key: String,
    pub base_url: String,
    pub timeout_secs: u64,
}

impl ClaidConfig {
    pub fn from_env() -> Option<Self> {
        let api_key = env::var("CLAID_API_KEY").ok()?;
        
        Some(Self {
            api_key,
            base_url: env::var("CLAID_BASE_URL")
                .unwrap_or_else(|_| "https://api.claid.ai/v1".to_string()),
            timeout_secs: 60,
        })
    }
    
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            base_url: "https://api.claid.ai/v1".to_string(),
            timeout_secs: 60,
        }
    }
}

/// 图片增强请求
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageEnhanceRequest {
    pub image_url: String,
    pub enhance_type: String, // upscale, restore, colorize
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upscale_factor: Option<u32>, // 2, 4, 8
}

/// 图片增强响应
#[derive(Debug, Deserialize)]
pub struct ImageEnhanceResponse {
    pub id: String,
    pub status: String, // processing, completed, failed
    pub output_url: Option<String>,
    pub error: Option<String>,
}

/// 背景移除请求
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundRemoveRequest {
    pub image_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>, // png, jpg
}

/// 背景移除响应
#[derive(Debug, Deserialize)]
pub struct BackgroundRemoveResponse {
    pub output_url: String,
    pub processing_time_ms: u64,
}

/// Claid.ai Provider
pub struct ClaidProvider {
    config: ClaidConfig,
    client: Client,
}

impl ClaidProvider {
    pub fn new(config: ClaidConfig) -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_secs))
            .build()
            .expect("Failed to create HTTP client");
        
        Self { config, client }
    }
    
    /// 图片增强/超分辨率
    pub async fn enhance_image(
        &self,
        image_url: String,
        enhance_type: String,
        upscale_factor: Option<u32>,
    ) -> Result<ImageEnhanceResponse> {
        info!(
            image_url = %image_url,
            enhance_type = %enhance_type,
            "开始图片增强"
        );
        
        let request = ImageEnhanceRequest {
            image_url,
            enhance_type,
            upscale_factor,
        };
        
        let response = self.client
            .post(format!("{}/images/enhance", self.config.base_url))
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| AppError::ExternalService(format!("Claid API 请求失败：{}", e)))?;
        
        if !response.status().is_success() {
            let status = response.status();
            error!(status = %status, "Claid API 返回错误");
            return Err(AppError::ExternalService(format!(
                "Claid API 返回错误状态码：{}",
                status
            )));
        }
        
        let result: ImageEnhanceResponse = response
            .json()
            .await
            .map_err(|e| AppError::ExternalService(format!("Failed to parse response: {}", e)))?;
        
        if result.status == "failed" {
            let error_msg = result.error.clone().unwrap_or_else(|| "未知错误".to_string());
            error!(error = %error_msg, "图片增强失败");
            return Err(AppError::ExternalService(format!("图片增强失败：{}", error_msg)));
        }
        
        info!(output_url = ?result.output_url, "图片增强完成");
        Ok(result)
    }
    
    /// 移除背景
    pub async fn remove_background(
        &self,
        image_url: String,
        output_format: Option<String>,
    ) -> Result<BackgroundRemoveResponse> {
        info!(
            image_url = %image_url,
            "开始移除背景"
        );
        
        let request = BackgroundRemoveRequest {
            image_url,
            output_format,
        };
        
        let response = self.client
            .post(format!("{}/images/remove-background", self.config.base_url))
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| AppError::ExternalService(format!("Claid API 请求失败：{}", e)))?;
        
        if !response.status().is_success() {
            let status = response.status();
            error!(status = %status, "Claid API 返回错误");
            return Err(AppError::ExternalService(format!(
                "Claid API 返回错误状态码：{}",
                status
            )));
        }
        
        let result: BackgroundRemoveResponse = response
            .json()
            .await
            .map_err(|e| AppError::ExternalService(format!("Failed to parse response: {}", e)))?;
        
        info!(output_url = %result.output_url, "背景移除完成");
        Ok(result)
    }
    
    /// 等待异步任务完成
    pub async fn wait_for_completion(
        &self,
        task_id: String,
        max_wait_secs: u64,
        poll_interval_secs: u64,
    ) -> Result<ImageEnhanceResponse> {
        use tokio::time::{sleep, Duration};
        
        let start = std::time::Instant::now();
        
        loop {
            if start.elapsed() > Duration::from_secs(max_wait_secs) {
                return Err(AppError::Internal("任务超时".to_string()));
            }
            
            // 查询任务状态
            let response = self.client
                .get(format!("{}/tasks/{}", self.config.base_url, task_id))
                .header("Authorization", format!("Bearer {}", self.config.api_key))
                .send()
                .await
                .map_err(|e| AppError::ExternalService(format!("查询任务失败：{}", e)))?;
            
            let result: ImageEnhanceResponse = response
                .json()
                .await
                .map_err(|e| AppError::ExternalService(format!("Failed to parse response: {}", e)))?;
            
            match result.status.as_str() {
                "completed" => return Ok(result),
                "failed" => {
                    let error_msg = result.error.clone().unwrap_or_else(|| "任务失败".to_string());
                    return Err(AppError::ExternalService(error_msg));
                }
                "processing" => {
                    sleep(Duration::from_secs(poll_interval_secs)).await;
                }
                _ => {
                    warn!(status = %result.status, "未知任务状态");
                    sleep(Duration::from_secs(poll_interval_secs)).await;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_config_from_env() {
        // 如果设置了环境变量，应该能成功加载
        std::env::set_var("CLAID_API_KEY", "test_key");
        let config = ClaidConfig::from_env();
        assert!(config.is_some());
        assert_eq!(config.unwrap().api_key, "test_key");
    }
}
