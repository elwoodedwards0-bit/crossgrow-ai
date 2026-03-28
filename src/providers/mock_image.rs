use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;

#[derive(Serialize, Deserialize)]
pub struct ImageGenerateInput {
    pub prompt: String,
    pub style: String,
    pub platform: String,
}

#[derive(Serialize, Deserialize)]
pub struct ImageGenerateOutput {
    pub url: String,
    pub size: String,
    pub aspect_ratio: String,
}

pub async fn generate_image(input: ImageGenerateInput) -> Result<ImageGenerateOutput, String> {
    // 模拟生成延迟
    sleep(Duration::from_secs(2)).await;
    
    // 生成模拟图片URL
    let sanitized = input.prompt.replace(' ', "-");
    let output = ImageGenerateOutput {
        url: format!("https://picsum.photos/seed/{}/800/600.jpg", sanitized),
        size: "800x600".to_string(),
        aspect_ratio: "4:3".to_string(),
    };
    
    Ok(output)
}