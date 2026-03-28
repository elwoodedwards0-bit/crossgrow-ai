use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;

#[derive(Serialize, Deserialize)]
pub struct CopyGenerateInput {
    pub prompt: String,
    pub style: String,
    pub platform: String,
    pub language: String,
}

#[derive(Serialize, Deserialize)]
pub struct CopyGenerateOutput {
    pub text: String,
    pub language: String,
}

pub async fn generate_copy(input: CopyGenerateInput) -> Result<CopyGenerateOutput, String> {
    // 模拟生成延迟
    sleep(Duration::from_secs(1)).await;
    
    // 生成模拟文案
    let output = CopyGenerateOutput {
        text: format!("Generated copy for: {}", input.prompt),
        language: input.language,
    };
    
    Ok(output)
}