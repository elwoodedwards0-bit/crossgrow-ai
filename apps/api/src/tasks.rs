use crate::db::Database;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct GenerationTask {
    pub id: Uuid,
    pub product_id: Uuid,
    pub task_type: String, // image, video, copy, localize
    pub status: String,    // pending, running, success, failed
    pub input: serde_json::Value,
    pub output: Option<serde_json::Value>,
    pub error_message: Option<String>,
    pub retry_count: i32,
}

#[derive(Serialize, Deserialize)]
pub struct BatchTask {
    pub id: String,
    pub name: String,
    pub status: String, // pending, running, completed, failed
    pub total_tasks: i32,
    pub completed_tasks: i32,
    pub failed_tasks: i32,
    pub error_message: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BatchTaskItem {
    pub id: String,
    pub batch_id: String,
    pub task_id: String,
    pub status: String, // pending, running, success, failed
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct CreateBatchTask {
    pub name: String,
    pub tasks: Vec<CreateGenerationTask>,
}

#[derive(Deserialize)]
pub struct CreateGenerationTask {
    pub product_id: Uuid,
    pub task_type: String,
    pub input: serde_json::Value,
}

pub async fn create_batch_task(db: &Database, name: String, tasks: Vec<CreateGenerationTask>) -> Result<String, String> {
    let batch_id = uuid::Uuid::new_v4();
    let now = chrono::Utc::now();
    
    // 创建批处理任务
    db.create_batch_task(
        batch_id,
        name,
        "pending".to_string(),
        tasks.len() as i32,
        0,
        Some(now),
    ).await
    .map_err(|e| format!("Failed to create batch task: {}", e))?;
    
    // 为每个任务创建批处理项并创建生成任务
    for (_index, task) in tasks.into_iter().enumerate() {
        let task_id = uuid::Uuid::new_v4();
        
        // 创建生成任务
        let create_task = crate::db::CreateGenerationTask {
            product_id: task.product_id,
            task_type: task.task_type,
            input: task.input,
        };
        
        db.create_generation_task(create_task).await
        .map_err(|e| format!("Failed to create generation task: {}", e))?;
        
        // 创建批处理项
        db.create_batch_task_item(
            uuid::Uuid::new_v4(),
            batch_id,
            task_id,
            "pending".to_string(),
            Some(now),
        ).await
        .map_err(|e| format!("Failed to create batch task item: {}", e))?;
    }
    
    Ok(batch_id.to_string())
}

pub async fn process_batch_task(db: &Database, batch_id: String) -> Result<(), String> {
    let batch_uuid = batch_id
        .parse::<Uuid>()
        .map_err(|_| "Invalid batch_id format".to_string())?;

    // 获取批处理任务
    let batch = db.get_batch_task(batch_uuid).await
        .map_err(|e| format!("Failed to get batch task: {}", e))?
        .ok_or("Batch task not found".to_string())?;
    
    // 检查批处理任务状态
    if batch.status != "pending" {
        return Err(format!("Batch task is not in pending state: {}", batch.status));
    }
    
    // 更新批处理任务状态为 running
    db.update_batch_task_status(
        batch.id,
        "running".to_string(),
        batch.total_count,
        batch.completed_count,
        None,
        Some(chrono::Utc::now()),
    ).await
    .map_err(|e| format!("Failed to update batch task status: {}", e))?;
    
    // 获取所有批处理项
    let batch_items = db.get_batch_task_items(batch.id).await
        .map_err(|e| format!("Failed to get batch task items: {}", e))?;
    
    let mut completed_count = 0;
    let mut failed_count = 0;
    
    // 处理每个批处理项
    for item in batch_items {
        if item.status != "pending" {
            continue;
        }
        
        // 获取生成任务
        let generation_task = db.get_generation_task(item.task_id).await
            .map_err(|e| format!("Failed to get generation task: {}", e))?
            .ok_or("Generation task not found".to_string())?;
        
        // 处理生成任务
        match process_generation_task(db, generation_task.id).await {
            Ok(_) => {
                // 更新批处理项状态为success
                db.update_batch_task_item_status(
                    item.id.clone(),
                    "success".to_string(),
                ).await
                .map_err(|e| format!("Failed to update batch task item status: {}", e))?;
                
                completed_count += 1;
            }
            Err(_e) => {
                // 更新批处理项状态为 failed
                db.update_batch_task_item_status(
                    item.id.clone(),
                    "failed".to_string(),
                ).await
                .map_err(|e| format!("Failed to update batch task item status: {}", e))?;
                
                failed_count += 1;
            }
        }
    }
    
    // 更新批处理任务状态
    let final_status = if failed_count > 0 { "failed" } else { "completed" };
    db.update_batch_task_status(
        batch_uuid,
        final_status.to_string(),
        batch.total_count,
        completed_count,
        if failed_count > 0 { Some(format!("{} tasks failed", failed_count)) } else { None },
        Some(chrono::Utc::now()),
    ).await
    .map_err(|e| format!("Failed to update batch task status: {}", e))?;
    
    Ok(())
}

pub async fn get_batch_task(db: &Database, batch_id: String) -> Result<crate::db::BatchTask, String> {
    let batch_uuid = batch_id
        .parse::<Uuid>()
        .map_err(|_| "Invalid batch_id format".to_string())?;

    db.get_batch_task(batch_uuid).await
        .map_err(|e| format!("Failed to get batch task: {}", e))
        .and_then(|opt| opt.ok_or_else(|| "Batch task not found".to_string()))
}

pub async fn get_batch_task_items(db: &Database, batch_id: String) -> Result<Vec<crate::db::BatchTaskItem>, String> {
    let batch_uuid = batch_id
        .parse::<Uuid>()
        .map_err(|_| "Invalid batch_id format".to_string())?;

    db.get_batch_task_items(batch_uuid).await
        .map_err(|e| format!("Failed to get batch task items: {}", e))
}

pub async fn process_generation_task(db: &Database, task_id: Uuid) -> Result<(), String> {
    // 获取任务
    let task = db.get_generation_task(task_id.clone()).await
        .map_err(|e| format!("Failed to get task: {}", e))?
        .ok_or("Task not found".to_string())?;
    
    // 更新状态为 running
    db.update_generation_task_status(
        task_id.clone(),
        "running".to_string(),
        None,
        None,
    ).await
        .map_err(|e| format!("Failed to update task status: {}", e))?;
    
    // 获取任务输入（已经是 serde_json::Value）
    let input = task.input;
    
    // 获取目标语言
    let target_language = input.get("locale")
        .and_then(|v| v.as_str())
        .unwrap_or("en");
    
    // 获取或生成版本号 - 从输入中获取，如果不存在则默认为 0
    let version = input.get("version")
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let new_version = version + 1;
    
    // 本地化文本函数
    fn localize_text(text: &str, target_language: &str) -> String {
        match target_language {
            "en" => text.to_string(),
            "es" => format!("{} (Spanish)", text),
            "pt" => format!("{} (Portuguese)", text),
            "ja" => format!("{} (Japanese)", text),
            "id" => format!("{} (Indonesian)", text),
            "th" => format!("{} (Thai)", text),
            _ => format!("{} (Localized)", text),
        }
    }
    
    // 根据任务类型处理
    let result = match task.task_type.as_str() {
        "image" => {
            let asset = serde_json::json!({
                "type": "image",
                "url": "https://picsum.photos/seed/{}/800/600.jpg".replace("{}", &task_id.to_string()),
                "size": "800x600",
                "aspect_ratio": "4:3",
                "version": new_version
            });
            
            // 保存资产到数据库
            db.create_asset(
                task_id.to_string(),
                "image".to_string(),
                asset["url"].as_str().unwrap().to_string(),
                asset["size"].as_str().unwrap().to_string(),
                asset["aspect_ratio"].as_str().unwrap().to_string(),
                None,
                new_version,
                "draft".to_string()
            ).await
            .map_err(|e| format!("Failed to create asset: {}", e))?;
            
            asset
        }
        "video" => {
            let asset = serde_json::json!({
                "type": "video",
                "url": "https://via.placeholder.com/400x300?text=Generated+Video",
                "size": "400x300",
                "aspect_ratio": "16:9",
                "version": new_version
            });
            
            // 保存资产到数据库
            db.create_asset(
                task_id.to_string(),
                "video".to_string(),
                asset["url"].as_str().unwrap().to_string(),
                asset["size"].as_str().unwrap().to_string(),
                asset["aspect_ratio"].as_str().unwrap().to_string(),
                None,
                new_version,
                "draft".to_string()
            ).await
            .map_err(|e| format!("Failed to create asset: {}", e))?;
            
            asset
        }
        "copy" => {
            // 生成原始文案
            let original_text = "Generated copy text based on input";
            
            // 本地化文案
            let localized_text = localize_text(original_text, target_language);
            
            let asset = serde_json::json!({
                "type": "copy",
                "text": localized_text,
                "language": target_language,
                "version": new_version
            });
            
            // 保存资产到数据库
            db.create_asset(
                task_id.to_string(),
                "copy".to_string(),
                "".to_string(),
                "".to_string(),
                "".to_string(),
                Some(localized_text),
                new_version,
                "draft".to_string()
            ).await
            .map_err(|e| format!("Failed to create asset: {}", e))?;
            
            asset
        }
        "localize" => {
            // 获取需要本地化的文本
            let original_text = input.get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("Text to localize");
            
            // 本地化文本
            let localized_text = localize_text(original_text, target_language);
            
            let asset = serde_json::json!({
                "type": "localize",
                "localized_text": localized_text,
                "target_language": target_language,
                "version": new_version
            });
            
            // 保存资产到数据库
            db.create_asset(
                task_id.to_string(),
                "localize".to_string(),
                "".to_string(),
                "".to_string(),
                "".to_string(),
                Some(localized_text),
                new_version,
                "draft".to_string()
            ).await
            .map_err(|e| format!("Failed to create asset: {}", e))?;
            
            asset
        }
        _ => {
            return Err("Unsupported task type".to_string());
        }
    };
    
    // 更新状态为 success
    db.update_generation_task_status(
        task_id.clone(),
        "success".to_string(),
        Some(result),
        None,
    ).await
        .map_err(|e| format!("Failed to update task status: {}", e))?;
    
    Ok(())
}
