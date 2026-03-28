use crate::error_handling::{AppError, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::env;
use tracing::{info, warn, error};

/// Creatify AI 配置
#[derive(Debug, Clone)]
pub struct CreatifyConfig {
    pub api_key: String,
    pub base_url: String,
    pub timeout_secs: u64,
}

impl CreatifyConfig {
    pub fn from_env() -> Option<Self> {
        let api_key = env::var("CREATIFY_API_KEY").ok()?;
        
        Some(Self {
            api_key,
            base_url: env::var("CREATIFY_BASE_URL")
                .unwrap_or_else(|_| "https://api.creatify.ai/v1".to_string()),
            timeout_secs: 300, // 视频生成需要更长时间
        })
    }
    
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            base_url: "https://api.creatify.ai/v1".to_string(),
            timeout_secs: 300,
        }
    }
}

/// 视频生成请求
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoGenerateRequest {
    pub script: String,
    pub template_id: Option<String>,
    pub aspect_ratio: String, // 16:9, 9:16, 1:1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_music: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<u32>,
}

/// 视频生成响应
#[derive(Debug, Deserialize)]
pub struct VideoGenerateResponse {
    pub id: String,
    pub status: String, // processing, completed, failed
    pub video_url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub duration_secs: Option<u32>,
    pub error: Option<String>,
}

/// 文本转视频请求
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextToVideoRequest {
    pub text: String,
    pub style: String, // realistic, cartoon, anime
    #[serde(skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

/// Creatify AI Provider
pub struct CreatifyProvider {
    config: CreatifyConfig,
    client: Client,
}

impl CreatifyProvider {
    pub fn new(config: CreatifyConfig) -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_secs))
            .build()
            .expect("Failed to create HTTP client");
        
        Self { config, client }
    }
    
    /// 使用模板生成视频
    pub async fn generate_video_with_template(
        &self,
        script: String,
        template_id: Option<String>,
        aspect_ratio: String,
        voice_id: Option<String>,
    ) -> Result<VideoGenerateResponse> {
        info!(
            script_length = script.len(),
            template_id = ?template_id,
            aspect_ratio = %aspect_ratio,
            "开始生成视频"
        );
        
        let request = VideoGenerateRequest {
            script,
            template_id,
            aspect_ratio,
            voice_id,
            background_music: None,
            duration_secs: None,
        };
        
        let response = self.client
            .post(format!("{}/videos/generate", self.config.base_url))
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| AppError::ExternalService(format!("Creatify API 请求失败：{}", e)))?;
        
        if !response.status().is_success() {
            let status = response.status();
            error!(status = %status, "Creatify API 返回错误");
            return Err(AppError::ExternalService(format!(
                "Creatify API 返回错误状态码：{}",
                status
            )));
        }
        
        let result: VideoGenerateResponse = response
            .json()
            .await
            .map_err(|e| AppError::ExternalService(format!("Failed to parse response: {}", e)))?;
        
        if result.status == "failed" {
            let error_msg = result.error.clone().unwrap_or_else(|| "未知错误".to_string());
            error!(error = %error_msg, "视频生成失败");
            return Err(AppError::ExternalService(format!("视频生成失败：{}", error_msg)));
        }
        
        info!(video_id = %result.id, "视频生成任务已提交");
        Ok(result)
    }
    
    /// 文本直接转视频
    pub async fn text_to_video(
        &self,
        text: String,
        style: String,
        negative_prompt: Option<String>,
    ) -> Result<VideoGenerateResponse> {
        info!(
            text_length = text.len(),
            style = %style,
            "开始文本转视频"
        );
        
        let request = TextToVideoRequest {
            text,
            style,
            negative_prompt,
            seed: None,
        };
        
        let response = self.client
            .post(format!("{}/videos/text-to-video", self.config.base_url))
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| AppError::ExternalService(format!("Creatify API 请求失败：{}", e)))?;
        
        if !response.status().is_success() {
            let status = response.status();
            error!(status = %status, "Creatify API 返回错误");
            return Err(AppError::ExternalService(format!(
                "Creatify API 返回错误状态码：{}",
                status
            )));
        }
        
        let result: VideoGenerateResponse = response
            .json()
            .await
            .map_err(|e| AppError::ExternalService(format!("Creatify 响应解析失败：{}", e)))?;
        
        if result.status == "failed" {
            let error_msg = result.error.clone().unwrap_or_else(|| "未知错误".to_string());
            error!(error = %error_msg, "文本转视频失败");
            return Err(AppError::ExternalService(format!("文本转视频失败：{}", error_msg)));
        }
        
        info!(video_id = %result.id, "文本转视频任务已提交");
        Ok(result)
    }
    
    /// 等待视频生成完成
    pub async fn wait_for_completion(
        &self,
        task_id: String,
        max_wait_secs: u64,
        poll_interval_secs: u64,
    ) -> Result<VideoGenerateResponse> {
        use tokio::time::{sleep, Duration};
        
        let start = std::time::Instant::now();
        
        loop {
            if start.elapsed() > Duration::from_secs(max_wait_secs) {
                return Err(AppError::Internal(format!(
                    "任务超时（最大等待 {} 秒）",
                    max_wait_secs
                )));
            }
            
            // 查询任务状态
            let response = self.client
                .get(format!("{}/videos/{}", self.config.base_url, task_id))
                .header("Authorization", format!("Bearer {}", self.config.api_key))
                .send()
                .await
                .map_err(|e| AppError::ExternalService(format!("查询任务失败：{}", e)))?;
            
        let result: VideoGenerateResponse = response
            .json()
            .await
            .map_err(|e| AppError::ExternalService(format!("Failed to parse response: {}", e)))?;
            
            match result.status.as_str() {
                "completed" => {
                    info!(video_url = ?result.video_url, "视频生成完成");
                    return Ok(result);
                }
                "failed" => {
                    let error_msg = result.error.clone().unwrap_or_else(|| "任务失败".to_string());
                    error!(error = %error_msg, "视频生成失败");
                    return Err(AppError::ExternalService(error_msg));
                }
                "processing" => {
                    warn!("视频仍在处理中...");
                    sleep(Duration::from_secs(poll_interval_secs)).await;
                }
                _ => {
                    warn!(status = %result.status, "未知任务状态");
                    sleep(Duration::from_secs(poll_interval_secs)).await;
                }
            }
        }
    }
    
    /// 获取支持的模板列表
    pub async fn get_templates(&self) -> Result<Vec<TemplateInfo>> {
        info!("获取视频模板列表");
        
        let response = self.client
            .get(format!("{}/templates", self.config.base_url))
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .send()
            .await
            .map_err(|e| AppError::ExternalService(format!("获取模板失败：{}", e)))?;
        
        if !response.status().is_success() {
            let status = response.status();
            error!(status = %status, "Creatify API 返回错误");
            return Err(AppError::ExternalService(format!(
                "Creatify API 返回错误状态码：{}",
                status
            )));
        }
        
        let templates: Vec<TemplateInfo> = response
            .json()
            .await
            .map_err(|e| AppError::ExternalService(format!("Creatify 模板列表解析失败：{}", e)))?;
        
        info!(count = templates.len(), "获取到 {} 个模板", templates.len());
        Ok(templates)
    }
}

/// 模板信息
#[derive(Debug, Deserialize, Clone)]
pub struct TemplateInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub aspect_ratios: Vec<String>,
    pub duration_range: (u32, u32),
    pub thumbnail_url: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_config_from_env() {
        // 如果设置了环境变量，应该能成功加载
        std::env::set_var("CREATIFY_API_KEY", "test_key");
        let config = CreatifyConfig::from_env();
        assert!(config.is_some());
        assert_eq!(config.unwrap().api_key, "test_key");
    }
}
