use crate::error_handling::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::env;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn, error};

/// Provider 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderSettings {
    pub image_provider: String,  // mock, claid
    pub video_provider: String,  // mock, creatify
    pub claid_api_key: Option<String>,
    pub creatify_api_key: Option<String>,
    pub claid_base_url: Option<String>,
    pub creatify_base_url: Option<String>,
}

impl Default for ProviderSettings {
    fn default() -> Self {
        Self {
            image_provider: "mock".to_string(),
            video_provider: "mock".to_string(),
            claid_api_key: env::var("CLAID_API_KEY").ok(),
            creatify_api_key: env::var("CREATIFY_API_KEY").ok(),
            claid_base_url: env::var("CLAID_BASE_URL").ok(),
            creatify_base_url: env::var("CREATIFY_BASE_URL").ok(),
        }
    }
}

impl ProviderSettings {
    /// 从环境变量自动检测
    pub fn from_env() -> Self {
        let mut settings = Self::default();
        
        // 如果检测到 API Key，自动切换到真实 Provider
        if settings.claid_api_key.is_some() {
            settings.image_provider = "claid".to_string();
        }
        
        if settings.creatify_api_key.is_some() {
            settings.video_provider = "creatify".to_string();
        }
        
        settings
    }
    
    /// 验证配置是否有效
    pub fn validate(&self) -> Vec<String> {
        let mut errors = Vec::new();
        
        if self.image_provider == "claid" && self.claid_api_key.is_none() {
            errors.push("Claid API Key 未配置".to_string());
        }
        
        if self.video_provider == "creatify" && self.creatify_api_key.is_none() {
            errors.push("Creatify API Key 未配置".to_string());
        }
        
        errors
    }
    
    /// 获取可用的 Provider 列表
    pub fn get_available_providers(&self) -> Vec<String> {
        let mut providers = vec!["mock".to_string()];
        
        if self.claid_api_key.is_some() {
            providers.push("claid".to_string());
        }
        
        if self.creatify_api_key.is_some() {
            providers.push("creatify".to_string());
        }
        
        providers
    }
}

/// Provider 状态信息
#[derive(Debug, Serialize)]
pub struct ProviderStatus {
    pub image_provider: String,
    pub video_provider: String,
    pub claid_configured: bool,
    pub creatify_configured: bool,
    pub available_providers: Vec<String>,
}

/// Provider 配置管理器（支持运行时更新）
pub struct ProviderConfigManager {
    settings: Arc<RwLock<ProviderSettings>>,
}

impl ProviderConfigManager {
    pub fn new(settings: ProviderSettings) -> Self {
        Self {
            settings: Arc::new(RwLock::new(settings)),
        }
    }
    
    /// 创建默认配置管理器
    pub fn from_env() -> Self {
        let settings = ProviderSettings::from_env();
        Self::new(settings)
    }
    
    /// 获取当前配置
    pub async fn get_settings(&self) -> ProviderSettings {
        self.settings.read().await.clone()
    }
    
    /// 更新配置
    pub async fn update_settings(&self, new_settings: ProviderSettings) -> Result<()> {
        // 验证配置
        let errors = new_settings.validate();
        if !errors.is_empty() {
            return Err(AppError::Validation(format!(
                "配置验证失败：{}",
                errors.join(", ")
            )));
        }
        
        info!("更新 Provider 配置");
        *self.settings.write().await = new_settings;
        
        Ok(())
    }
    
    /// 获取 Provider 状态
    pub async fn get_status(&self) -> ProviderStatus {
        let settings = self.settings.read().await;
        
        ProviderStatus {
            image_provider: settings.image_provider.clone(),
            video_provider: settings.video_provider.clone(),
            claid_configured: settings.claid_api_key.is_some(),
            creatify_configured: settings.creatify_api_key.is_some(),
            available_providers: settings.get_available_providers(),
        }
    }
    
    /// 切换图片 Provider
    pub async fn switch_image_provider(&self, provider: &str) -> Result<()> {
        let mut settings = self.settings.write().await;
        
        match provider {
            "mock" => {
                settings.image_provider = "mock".to_string();
            }
            "claid" => {
                if settings.claid_api_key.is_none() {
                    return Err(AppError::Validation("Claid API Key 未配置".to_string()));
                }
                settings.image_provider = "claid".to_string();
            }
            _ => {
                return Err(AppError::Validation(format!("未知的 Provider: {}", provider)));
            }
        }
        
        info!("切换图片 Provider 为：{}", provider);
        Ok(())
    }
    
    /// 切换视频 Provider
    pub async fn switch_video_provider(&self, provider: &str) -> Result<()> {
        let mut settings = self.settings.write().await;
        
        match provider {
            "mock" => {
                settings.video_provider = "mock".to_string();
            }
            "creatify" => {
                if settings.creatify_api_key.is_none() {
                    return Err(AppError::Validation("Creatify API Key 未配置".to_string()));
                }
                settings.video_provider = "creatify".to_string();
            }
            _ => {
                return Err(AppError::Validation(format!("未知的 Provider: {}", provider)));
            }
        }
        
        info!("切换视频 Provider 为：{}", provider);
        Ok(())
    }
}

/// 更新 Provider 配置请求
#[derive(Debug, Deserialize)]
pub struct UpdateProviderConfigRequest {
    pub image_provider: Option<String>,
    pub video_provider: Option<String>,
    pub claid_api_key: Option<String>,
    pub creatify_api_key: Option<String>,
    pub claid_base_url: Option<String>,
    pub creatify_base_url: Option<String>,
}

/// 测试 Provider 连接
pub async fn test_provider_connection(provider_type: &str, api_key: &str) -> Result<bool> {
    use reqwest::Client;
    
    let client = Client::new();
    
    match provider_type {
        "claid" => {
            // 测试 Claid API 连接
            let response = client
                .get("https://api.claid.ai/v1/health")
                .header("Authorization", format!("Bearer {}", api_key))
                .send()
                .await;
            
            match response {
                Ok(resp) => {
                    if resp.status().is_success() {
                        info!("Claid API 连接测试成功");
                        Ok(true)
                    } else {
                        warn!("Claid API 连接测试失败：{}", resp.status());
                        Ok(false)
                    }
                }
                Err(e) => {
                    error!("Claid API 连接测试错误：{}", e);
                    Ok(false)
                }
            }
        }
        "creatify" => {
            // 测试 Creatify API 连接
            let response = client
                .get("https://api.creatify.ai/v1/health")
                .header("Authorization", format!("Bearer {}", api_key))
                .send()
                .await;
            
            match response {
                Ok(resp) => {
                    if resp.status().is_success() {
                        info!("Creatify API 连接测试成功");
                        Ok(true)
                    } else {
                        warn!("Creatify API 连接测试失败：{}", resp.status());
                        Ok(false)
                    }
                }
                Err(e) => {
                    error!("Creatify API 连接测试错误：{}", e);
                    Ok(false)
                }
            }
        }
        _ => {
            Err(AppError::Validation(format!("未知的 Provider 类型：{}", provider_type)))
        }
    }
}
