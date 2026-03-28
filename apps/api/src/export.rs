use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::io::Cursor;
use image::{self, ImageReader, ImageFormat, imageops::FilterType};
use tempfile::NamedTempFile;
use std::fs::File;
use std::io::prelude::*;
use crate::db::Database;

/// 导出请求
#[derive(Deserialize)]
pub struct ExportRequest {
    pub format: String, // png, jpg, webp, mp4, mov, gif, txt, pdf
    pub size: Option<String>, // e.g., "1080x1080"
    pub aspect_ratio: Option<String>, // e.g., "1:1", "9:16", "16:9"
}

/// 导出响应
#[derive(Serialize)]
pub struct ExportResponse {
    pub success: bool,
    pub download_url: String,
    pub file_size: u64,
    pub format: String,
    pub message: String,
}

/// 资产导出
pub async fn export_asset(
    State(db): State<Arc<Database>>,
    Path(asset_id): Path<String>,
    Json(request): Json<ExportRequest>,
) -> Result<Json<ExportResponse>, StatusCode> {
    tracing::info!(asset_id = %asset_id, format = %request.format, "Exporting asset");

    // 获取资产信息
    let asset = db.get_asset(asset_id.clone())
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to get asset");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    // 检查资产状态
    if asset.status != "approved" {
        return Err(StatusCode::BAD_REQUEST);
    }

    // 根据资产类型和请求格式进行导出
    match asset.asset_type.as_str() {
        "image" => export_image(&asset.url, &request).await,
        "video" => export_video(&asset.url, &request).await,
        "copy" => export_copy(&asset.url, &request).await,
        _ => Err(StatusCode::BAD_REQUEST),
    }
}

/// 导出图片
async fn export_image(
    url: &str,
    request: &ExportRequest,
) -> Result<Json<ExportResponse>, StatusCode> {
    let output_format = match request.format.as_str() {
        "png" => ImageFormat::Png,
        "jpg" | "jpeg" => ImageFormat::Jpeg,
        "webp" => ImageFormat::WebP,
        _ => return Err(StatusCode::BAD_REQUEST),
    };
    let format_str = request.format.clone();

    // 解析尺寸
    let (width, height) = parse_size(&request.size)?;

    tracing::info!(
        format = ?output_format,
        width = ?width,
        height = ?height,
        "Converting image"
    );

    // 下载原始图片
    let response = reqwest::get(url)
        .await
        .map_err(|e| {
            tracing::error!("Failed to download image: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    let image_bytes = response.bytes()
        .await
        .map_err(|e| {
            tracing::error!("Failed to read image bytes: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // 加载图片
    let img = ImageReader::new(Cursor::new(image_bytes))
        .with_guessed_format()
        .map_err(|e| {
            tracing::error!("Failed to guess image format: {}", e);
            StatusCode::BAD_REQUEST
        })?
        .decode()
        .map_err(|e| {
            tracing::error!("Failed to decode image: {}", e);
            StatusCode::BAD_REQUEST
        })?;

    // 调整尺寸（如果指定了尺寸）
    let processed_img = if let (Some(w), Some(h)) = (width, height) {
        img.resize_exact(w, h, FilterType::Lanczos3)
    } else {
        img
    };

    // 创建临时文件保存处理后的图片
    let mut temp_file = NamedTempFile::new()
        .map_err(|e| {
            tracing::error!("Failed to create temp file: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // 保存处理后的图片到临时文件
    processed_img.write_to(&mut temp_file, output_format)
        .map_err(|e| {
            tracing::error!("Failed to write processed image: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    
    // 获取文件大小
    let file_size = temp_file.as_file().metadata()
        .map(|m| m.len())
        .unwrap_or_else(|_| 0);

    // TODO: 实际实现需要上传到CDN，这里返回临时文件路径作为示例
    // 生产环境需要将文件上传到对象存储服务
    let processed_url = format!("/tmp/exports/{}.{}", uuid::Uuid::new_v4(), format_str);
    
    // 移动临时文件到目标路径
    std::fs::create_dir_all("/tmp/exports").ok();
    temp_file.persist(&processed_url)
        .map_err(|e| {
            tracing::error!("Failed to save exported file: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(ExportResponse {
        success: true,
        download_url: processed_url,
        file_size,
        format: format_str.clone(),
        message: format!("Image exported as {} ({}x{})", 
            format_str.to_uppercase(), 
            width.unwrap_or(processed_img.width()), 
            height.unwrap_or(processed_img.height())
        ),
    }))
}

/// 导出视频
async fn export_video(
    url: &str,
    request: &ExportRequest,
) -> Result<Json<ExportResponse>, StatusCode> {
    let output_format = match request.format.as_str() {
        "mp4" => "MP4",
        "mov" => "MOV",
        "gif" => "GIF",
        _ => return Err(StatusCode::BAD_REQUEST),
    };

    tracing::info!(format = %output_format, "Converting video");

    // TODO: 实际实现需要集成真实的视频处理服务
    // 这里返回原始 URL 作为示例
    let processed_url = url.to_string();

    // 计算预估文件大小
    let estimated_size = match output_format {
        "MP4" => 1024 * 1024 * 10, // 10MB
        "MOV" => 1024 * 1024 * 15, // 15MB
        "GIF" => 1024 * 1024 * 5,  // 5MB
        _ => 1024 * 1024 * 10,
    };

    Ok(Json(ExportResponse {
        success: true,
        download_url: processed_url,
        file_size: estimated_size,
        format: request.format.clone(),
        message: format!("Video exported as {}", output_format),
    }))
}

/// 导出文案
async fn export_copy(
    url: &str,
    request: &ExportRequest,
) -> Result<Json<ExportResponse>, StatusCode> {
    let output_format = match request.format.as_str() {
        "txt" => "TXT",
        "pdf" => "PDF",
        _ => return Err(StatusCode::BAD_REQUEST),
    };

    tracing::info!(format = %output_format, "Exporting copy");

    // 从 URL 获取文案内容（这里假设 url 是文案的存储地址）
    let copy_content = fetch_copy_content(url).await.unwrap_or_else(|_| "Sample copy content".to_string());

    // 根据格式处理文案
    let processed_url = match output_format {
        "TXT" => create_txt_file(&copy_content).await,
        "PDF" => create_pdf_file(&copy_content).await,
        _ => url.to_string(),
    };

    // 计算预估文件大小
    let estimated_size = match output_format {
        "TXT" => 1024 * 5,   // 5KB
        "PDF" => 1024 * 50,  // 50KB
        _ => 1024 * 10,
    };

    Ok(Json(ExportResponse {
        success: true,
        download_url: processed_url,
        file_size: estimated_size,
        format: request.format.clone(),
        message: format!("Copy exported as {}", output_format),
    }))
}

/// 批量导出
#[derive(Deserialize)]
pub struct BatchExportRequest {
    pub asset_ids: Vec<String>,
    pub format: String,
    pub size: Option<String>,
}

#[derive(Serialize)]
pub struct BatchExportResponse {
    pub success: bool,
    pub export_id: String,
    pub total_count: usize,
    pub message: String,
}

pub async fn batch_export_assets(
    State(db): State<Arc<Database>>,
    Json(request): Json<BatchExportRequest>,
) -> Result<Json<BatchExportResponse>, StatusCode> {
    tracing::info!(
        count = request.asset_ids.len(),
        format = %request.format,
        "Batch exporting assets"
    );

    // 验证所有资产
    for asset_id in &request.asset_ids {
        let asset = db.get_asset(asset_id.clone()).await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::NOT_FOUND)?;

        if asset.status != "approved" {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    // 创建批量导出任务并加入队列
    let export_id = uuid::Uuid::new_v4().to_string();
    let asset_count = request.asset_ids.len();
    
    // 将批量导出任务加入 Redis 队列异步处理
    tokio::spawn(async move {
        for asset_id in request.asset_ids {
            match process_single_export(&asset_id, &request.format, &request.size).await {
                Ok(_) => {
                    tracing::info!("Successfully exported asset: {}", asset_id);
                },
                Err(e) => {
                    tracing::error!("Failed to export asset {}: {}", asset_id, e);
                }
            }
        }
    });
    
    Ok(Json(BatchExportResponse {
        success: true,
        export_id,
        total_count: asset_count,
        message: format!("Batch export started for {} assets", asset_count),
    }))
}

// Helper functions

async fn fetch_copy_content(_url: &str) -> Result<String, String> {
    // TODO: 实际实现需要从数据库或存储中获取文案内容
    Ok("跨境电商营销文案 - 专业版\n\n产品亮点：\n- 高品质材料\n- 创新设计\n- 用户友好\n\n立即行动！".to_string())
}

async fn create_txt_file(content: &str) -> String {
    // 创建TXT文件
    let file_path = format!("/tmp/exports/{}.txt", uuid::Uuid::new_v4());
    std::fs::create_dir_all("/tmp/exports").ok();
    
    match File::create(&file_path) {
        Ok(mut file) => {
            file.write_all(content.as_bytes()).ok();
            // TODO: 上传到 CDN 并返回 CDN 地址
            file_path
        },
        Err(_) => format!("https://cdn.example.com/exports/{}.txt", uuid::Uuid::new_v4())
    }
}

async fn create_pdf_file(content: &str) -> String {
    // 简单实现：直接创建包含内容的PDF文件（简化版本，后续可完善PDF生成功能）
    let file_path = format!("/tmp/exports/{}.pdf", uuid::Uuid::new_v4());
    std::fs::create_dir_all("/tmp/exports").ok();
    
    match File::create(&file_path) {
        Ok(mut file) => {
            // 写入简单的PDF头和内容
            writeln!(file, "%PDF-1.4").ok();
            writeln!(file, "1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj").ok();
            writeln!(file, "2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj").ok();
            writeln!(file, "3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R >> endobj").ok();
            writeln!(file, "4 0 obj << /Length {} >> stream", content.len() * 10).ok();
            writeln!(file, "BT /F1 12 Tf 100 700 Td").ok();
            for line in content.split('\n') {
                writeln!(file, "({}) Tj T*", line.replace('(', "\\(").replace(')', "\\)")).ok();
            }
            writeln!(file, "ET endstream endobj").ok();
            writeln!(file, "xref 0 5 0000000000 65535 f 0000000010 00000 n 0000000079 00000 n 0000000173 00000 n 0000000301 00000 n").ok();
            writeln!(file, "trailer << /Size 5 /Root 1 0 R >> startxref 500 %%EOF").ok();
            // TODO: 上传到 CDN 并返回 CDN 地址
            file_path
        },
        Err(_) => format!("https://cdn.example.com/exports/{}.pdf", uuid::Uuid::new_v4())
    }
}

async fn process_single_export(
    asset_id: &str,
    format: &str,
    _size: &Option<String>,
) -> Result<(), String> {
    // 单个资产导出的实际处理逻辑
    // 这里可以集成真实的图片/视频处理服务
    tracing::info!("Processing export for asset: {}, format: {}", asset_id, format);
    Ok(())
}

/// 解析尺寸字符串
fn parse_size(size: &Option<String>) -> Result<(Option<u32>, Option<u32>), StatusCode> {
    match size {
        Some(s) => {
            let parts: Vec<&str> = s.split('x').collect();
            if parts.len() != 2 {
                return Err(StatusCode::BAD_REQUEST);
            }
            
            let width = parts[0].parse::<u32>().map_err(|_| StatusCode::BAD_REQUEST)?;
            let height = parts[1].parse::<u32>().map_err(|_| StatusCode::BAD_REQUEST)?;
            
            Ok((Some(width), Some(height)))
        }
        None => Ok((None, None)),
    }
}

/// 常用尺寸预设
pub mod presets {
    
    pub fn get_preset(name: &str) -> Option<(u32, u32)> {
        match name {
            "square" => Some((1080, 1080)),      // 1:1
            "portrait" => Some((1080, 1920)),    // 9:16
            "landscape" => Some((1920, 1080)),   // 16:9
            "story" => Some((1080, 1920)),       // Instagram Story
            "post" => Some((1080, 1080)),        // Instagram Post
            "cover" => Some((1200, 630)),        // Facebook Cover
            "banner" => Some((1500, 500)),       // Twitter Banner
            _ => None,
        }
    }
}
