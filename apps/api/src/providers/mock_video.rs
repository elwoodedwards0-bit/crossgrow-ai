use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;

#[derive(Serialize, Deserialize)]
pub struct VideoGenerateInput {
    pub prompt: String,
    pub style: String,
    pub platform: String,
    pub duration: u32,
}

#[derive(Serialize, Deserialize)]
pub struct VideoGenerateOutput {
    pub url: String,
    pub duration: u32,
    pub format: String,
}

pub async fn generate_video(input: VideoGenerateInput) -> Result<VideoGenerateOutput, String> {
    // 模拟生成延迟
    sleep(Duration::from_secs(3)).await;
    
    // 生成模拟视频URL
    let sanitized = input.prompt.replace(' ', "-");
    let output = VideoGenerateOutput {
        url: format!("https://picsum.photos/seed/{}/video.mp4", sanitized),
        duration: input.duration,
        format: "mp4".to_string(),
    };
    
    Ok(output)
}