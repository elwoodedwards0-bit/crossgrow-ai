use crate::providers::claid::{ClaidConfig, ClaidProvider};
use crate::providers::creatify::{CreatifyConfig, CreatifyProvider};
use std::sync::Arc;
use tracing::{info, warn};

/// 自定义 Result 类型别名
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Provider 类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderType {
    Mock,
    Claid,
    Creatify,
}

/// Provider 配置
#[derive(Debug, Clone)]
pub struct ProviderManagerConfig {
    pub image_provider_type: ProviderType,
    pub video_provider_type: ProviderType,
    pub claid_config: Option<ClaidConfig>,
    pub creatify_config: Option<CreatifyConfig>,
    /// Fallback 开关
    pub enable_fallback: bool,
}

impl Default for ProviderManagerConfig {
    fn default() -> Self {
        Self {
            image_provider_type: ProviderType::Mock,
            video_provider_type: ProviderType::Mock,
            claid_config: ClaidConfig::from_env(),
            creatify_config: CreatifyConfig::from_env(),
            enable_fallback: true,
        }
    }
}

impl ProviderManagerConfig {
    /// 从环境变量自动检测配置
    pub fn from_env() -> Self {
        let claid_config = ClaidConfig::from_env();
        let creatify_config = CreatifyConfig::from_env();
        
        // 根据可用的 API Key 自动选择 Provider
        let image_provider_type = if claid_config.is_some() {
            info!("检测到 Claid API Key，使用 Claid 作为图片 Provider");
            ProviderType::Claid
        } else {
            warn!("未检测到 Claid API Key，使用 Mock Provider");
            ProviderType::Mock
        };
        
        let video_provider_type = if creatify_config.is_some() {
            info!("检测到 Creatify API Key，使用 Creatify 作为视频 Provider");
            ProviderType::Creatify
        } else {
            warn!("未检测到 Creatify API Key，使用 Mock Provider");
            ProviderType::Mock
        };
        
        Self {
            image_provider_type,
            video_provider_type,
            claid_config,
            creatify_config,
            enable_fallback: true,
        }
    }
}

/// Provider 管理器（统一入口）
pub struct UnifiedProviderManager {
    config: ProviderManagerConfig,
    claid_provider: Option<Arc<ClaidProvider>>,
    creatify_provider: Option<Arc<CreatifyProvider>>,
}

impl UnifiedProviderManager {
    pub fn new(config: ProviderManagerConfig) -> Self {
        let claid_provider = config.claid_config.clone()
            .map(|c| Arc::new(ClaidProvider::new(c)));
        
        let creatify_provider = config.creatify_config.clone()
            .map(|c| Arc::new(CreatifyProvider::new(c)));
        
        Self {
            config,
            claid_provider,
            creatify_provider,
        }
    }
    
    /// 创建默认配置的管理器（从环境变量加载）
    pub fn from_env() -> Self {
        let config = ProviderManagerConfig::from_env();
        Self::new(config)
    }
    
    /// 获取图片 Provider（带 Fallback）
    pub fn get_image_provider(&self) -> ImageProviderEnum {
        match (self.config.image_provider_type, &self.claid_provider) {
            (ProviderType::Claid, Some(provider)) => {
                info!("使用 Claid 图片 Provider");
                ImageProviderEnum::Claid(provider.clone())
            }
            _ => {
                info!("使用 Mock 图片 Provider");
                ImageProviderEnum::Mock
            }
        }
    }
    
    /// 获取视频 Provider（带 Fallback）
    pub fn get_video_provider(&self) -> VideoProviderEnum {
        match (self.config.video_provider_type, &self.creatify_provider) {
            (ProviderType::Creatify, Some(_provider)) => {
                info!("使用 Creatify 视频 Provider");
                VideoProviderEnum::Creatify(self.creatify_provider.clone().unwrap())
            }
            _ => {
                info!("使用 Mock 视频 Provider");
                VideoProviderEnum::Mock
            }
        }
    }
    
    /// 手动切换到 Mock Provider
    pub fn force_mock_mode(&mut self) {
        warn!("强制切换到 Mock 模式");
        self.config.image_provider_type = ProviderType::Mock;
        self.config.video_provider_type = ProviderType::Mock;
    }
    
    /// 检查真实 Provider 是否可用
    pub fn is_real_provider_available(&self) -> bool {
        self.claid_provider.is_some() || self.creatify_provider.is_some()
    }
    
    /// 获取 Provider 状态信息
    pub fn get_provider_status(&self) -> ProviderStatus {
        ProviderStatus {
            image_provider: format!("{:?}", self.config.image_provider_type),
            video_provider: format!("{:?}", self.config.video_provider_type),
            claid_available: self.claid_provider.is_some(),
            creatify_available: self.creatify_provider.is_some(),
            fallback_enabled: self.config.enable_fallback,
        }
    }
}

/// 图片 Provider 枚举（支持多种实现）
#[derive(Clone)]
pub enum ImageProviderEnum {
    Claid(Arc<ClaidProvider>),
    Mock,
}

impl ImageProviderEnum {
    /// 图片增强（统一接口）
    pub async fn enhance_image(
        &self,
        image_url: String,
        enhance_type: String,
        upscale_factor: Option<u32>,
    ) -> Result<String> {
        match self {
            ImageProviderEnum::Claid(provider) => {
                let response = provider.enhance_image(image_url, enhance_type, upscale_factor).await?;
                Ok(response.output_url.unwrap_or_default())
            }
            ImageProviderEnum::Mock => {
                // Mock 实现
                Ok(format!("https://mock.example.com/enhanced/{}", image_url))
            }
        }
    }
    
    /// 移除背景（统一接口）
    pub async fn remove_background(&self, image_url: String) -> Result<String> {
        match self {
            ImageProviderEnum::Claid(provider) => {
                let response = provider.remove_background(image_url, None).await?;
                Ok(response.output_url)
            }
            ImageProviderEnum::Mock => {
                // Mock 实现
                Ok(format!("https://mock.example.com/nobg/{}", image_url))
            }
        }
    }
}

/// 视频 Provider 枚举（支持多种实现）
#[derive(Clone)]
pub enum VideoProviderEnum {
    Creatify(Arc<CreatifyProvider>),
    Mock,
}

impl VideoProviderEnum {
    /// 生成视频（统一接口）
    pub async fn generate_video(
        &self,
        script: String,
        template_id: Option<String>,
        aspect_ratio: String,
    ) -> Result<String> {
        match self {
            VideoProviderEnum::Creatify(provider) => {
                let response = provider.generate_video_with_template(
                    script,
                    template_id,
                    aspect_ratio,
                    None,
                ).await?;
                
                Ok(response.video_url.unwrap_or_default())
            }
            VideoProviderEnum::Mock => {
                // Mock 实现
                Ok("https://mock.example.com/video.mp4".to_string())
            }
        }
    }
    
    /// 文本转视频（统一接口）
    pub async fn text_to_video(&self, text: String, style: String) -> Result<String> {
        match self {
            VideoProviderEnum::Creatify(provider) => {
                let response = provider.text_to_video(text, style, None).await?;
                Ok(response.video_url.unwrap_or_default())
            }
            VideoProviderEnum::Mock => {
                // Mock 实现
                Ok("https://mock.example.com/text-to-video.mp4".to_string())
            }
        }
    }
}

/// Provider 状态信息
#[derive(Debug)]
pub struct ProviderStatus {
    pub image_provider: String,
    pub video_provider: String,
    pub claid_available: bool,
    pub creatify_available: bool,
    pub fallback_enabled: bool,
}

/// 简化的 Provider 调用示例
pub mod examples {
    use super::*;
    
    /// 示例：如何使用统一的 Provider Manager
    pub async fn example_usage() {
        // 1. 从环境变量自动加载配置
        let manager = UnifiedProviderManager::from_env();
        
        // 2. 获取 Provider 状态
        let status = manager.get_provider_status();
        println!("Image Provider: {}", status.image_provider);
        println!("Video Provider: {}", status.video_provider);
        
        // 3. 使用图片 Provider（自动选择真实或 Mock）
        let image_provider = manager.get_image_provider();
        match image_provider.enhance_image(
            "https://example.com/image.jpg".to_string(),
            "upscale".to_string(),
            Some(4),
        ).await {
            Ok(url) => println!("Enhanced image URL: {}", url),
            Err(e) => eprintln!("Error: {}", e),
        }
        
        // 4. 使用视频 Provider
        let video_provider = manager.get_video_provider();
        match video_provider.generate_video(
            "这是一个产品演示视频".to_string(),
            None,
            "16:9".to_string(),
        ).await {
            Ok(url) => println!("Video URL: {}", url),
            Err(e) => eprintln!("Error: {}", e),
        }
    }
}
