use serde::{Deserialize, Serialize};
use std::error::Error;

pub mod mock_image;
pub mod mock_video;
pub mod mock_copy;
pub mod mock_localize;
pub mod claid;
pub mod creatify;
pub mod unified_manager;
pub mod config;

#[async_trait::async_trait]
pub trait Provider {
    type Input;
    type Output;

    async fn generate(&self, input: Self::Input) -> Result<Self::Output, Box<dyn Error + Send + Sync>>;
}

#[derive(Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub provider_type: String,
    pub enabled: bool,
}

pub struct ProviderManager {
    config: ProviderConfig,
}

impl ProviderManager {
    pub fn new(config: ProviderConfig) -> Self {
        Self { config }
    }

    pub fn get_provider(&self) -> Box<dyn Provider<Input = mock_image::ImageGenerateInput, Output = mock_image::ImageGenerateOutput> + Send + Sync> {
        if self.config.provider_type == "mock" {
            Box::new(MockImageProvider)
        } else {
            // 可以添加其他Provider实现
            Box::new(MockImageProvider)
        }
    }

    pub fn get_video_provider(&self) -> Box<dyn Provider<Input = mock_video::VideoGenerateInput, Output = mock_video::VideoGenerateOutput> + Send + Sync> {
        if self.config.provider_type == "mock" {
            Box::new(MockVideoProvider)
        } else {
            Box::new(MockVideoProvider)
        }
    }

    pub fn get_copy_provider(&self) -> Box<dyn Provider<Input = mock_copy::CopyGenerateInput, Output = mock_copy::CopyGenerateOutput> + Send + Sync> {
        if self.config.provider_type == "mock" {
            Box::new(MockCopyProvider)
        } else {
            Box::new(MockCopyProvider)
        }
    }

    pub fn get_localize_provider(&self) -> Box<dyn Provider<Input = mock_localize::LocalizeGenerateInput, Output = mock_localize::LocalizeGenerateOutput> + Send + Sync> {
        if self.config.provider_type == "mock" {
            Box::new(MockLocalizeProvider)
        } else {
            Box::new(MockLocalizeProvider)
        }
    }
}

// Mock Image Provider
pub struct MockImageProvider;

#[async_trait::async_trait]
impl Provider for MockImageProvider {
    type Input = mock_image::ImageGenerateInput;
    type Output = mock_image::ImageGenerateOutput;

    async fn generate(&self, input: Self::Input) -> Result<Self::Output, Box<dyn Error + Send + Sync>> {
        use crate::providers::mock_image::generate_image;
        generate_image(input).await.map_err(|e| e.into())
    }
}

// Mock Video Provider
pub struct MockVideoProvider;

#[async_trait::async_trait]
impl Provider for MockVideoProvider {
    type Input = mock_video::VideoGenerateInput;
    type Output = mock_video::VideoGenerateOutput;

    async fn generate(&self, input: Self::Input) -> Result<Self::Output, Box<dyn Error + Send + Sync>> {
        use crate::providers::mock_video::generate_video;
        generate_video(input).await.map_err(|e| e.into())
    }
}

// Mock Copy Provider
pub struct MockCopyProvider;

#[async_trait::async_trait]
impl Provider for MockCopyProvider {
    type Input = mock_copy::CopyGenerateInput;
    type Output = mock_copy::CopyGenerateOutput;

    async fn generate(&self, input: Self::Input) -> Result<Self::Output, Box<dyn Error + Send + Sync>> {
        use crate::providers::mock_copy::generate_copy;
        generate_copy(input).await.map_err(|e| e.into())
    }
}

// Mock Localize Provider
pub struct MockLocalizeProvider;

#[async_trait::async_trait]
impl Provider for MockLocalizeProvider {
    type Input = mock_localize::LocalizeGenerateInput;
    type Output = mock_localize::LocalizeGenerateOutput;

    async fn generate(&self, input: Self::Input) -> Result<Self::Output, Box<dyn Error + Send + Sync>> {
        use crate::providers::mock_localize::generate_localize;
        generate_localize(input).await.map_err(|e| e.into())
    }
}
