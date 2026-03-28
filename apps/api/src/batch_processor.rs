use crate::db::Database;
use crate::error_handling::{AppError, Result};
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::time::{sleep, Duration};
use tracing::{info, warn, error, debug};
use uuid::Uuid;

/// 批量任务配置
#[derive(Debug, Clone)]
pub struct BatchConfig {
    /// 最大并发数
    pub max_concurrency: usize,
    /// 单个任务超时时间（秒）
    pub task_timeout_secs: u64,
    /// 失败重试次数
    pub retry_count: u32,
    /// 重试间隔（秒）
    pub retry_delay_secs: u64,
    /// 进度更新间隔（毫秒）
    pub progress_interval_ms: u64,
}

impl Default for BatchConfig {
    fn default() -> Self {
        Self {
            max_concurrency: 5,              // 默认 5 个并发
            task_timeout_secs: 300,          // 5 分钟超时
            retry_count: 3,                  // 重试 3 次
            retry_delay_secs: 5,             // 重试间隔 5 秒
            progress_interval_ms: 1000,      // 每秒更新进度
        }
    }
}

/// 批量任务执行器
pub struct BatchExecutor {
    db: Arc<Database>,
    config: BatchConfig,
}

impl BatchExecutor {
    pub fn new(db: Arc<Database>, config: BatchConfig) -> Self {
        Self { db, config }
    }

    /// 处理批量任务（带并发控制）
    pub async fn process_batch_with_concurrency(
        &self,
        batch_id: String,
    ) -> Result<()> {
        info!(batch_id = %batch_id, "开始处理批量任务");

        let batch_uuid = batch_id
            .parse::<Uuid>()
            .map_err(|_| AppError::Validation(format!("Invalid batch_id: {}", batch_id)))?;

        // 获取批处理任务
        let batch = self.db.get_batch_task(batch_uuid)
            .await
            .map_err(|e| AppError::Database(e))?
            .ok_or_else(|| AppError::NotFound(format!("批量任务 {}", batch_id)))?;

        // 检查状态
        if batch.status != "pending" {
            return Err(AppError::Validation(
                format!("批量任务不是待处理状态：{}", batch.status)
            ));
        }

        // 更新为运行中
        self.db.update_batch_task_status(
            batch_uuid,
            "running".to_string(),
            batch.total_count,
            0,
            None,
            Some(chrono::Utc::now()),
        )
        .await
        .map_err(|e| AppError::Database(e))?;

        // 获取所有批处理项
        let batch_items = self.db.get_batch_task_items(batch_uuid)
            .await
            .map_err(|e| AppError::Database(e))?;

        let total_items = batch_items.len();
        info!(total = total_items, "获取到 {} 个批处理项", total_items);

        // 创建信号量控制并发
        let semaphore = Arc::new(Semaphore::new(self.config.max_concurrency));
        
        // 进度追踪
        let completed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let failed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        
        // 启动进度监控任务
        let progress_db = self.db.clone();
        let progress_batch_uuid = batch_uuid;
        let progress_completed = completed.clone();
        let progress_failed = failed.clone();
        let total_items_clone = total_items;
        
        let progress_handle = tokio::spawn(async move {
            loop {
                sleep(Duration::from_millis(500)).await;
                
                let comp = progress_completed.load(std::sync::atomic::Ordering::Relaxed);
                let fail = progress_failed.load(std::sync::atomic::Ordering::Relaxed);
                let processed = comp + fail;
                
                if processed >= total_items_clone {
                    break;
                }
                
                debug!("进度：{}/{} (完成：{}, 失败：{})", processed, total_items_clone, comp, fail);
                
                // 更新数据库进度
                let _ = progress_db.update_batch_task_status(
                    progress_batch_uuid,
                    "running".to_string(),
                    total_items_clone as i32,
                    comp as i32,
                    None,
                    Some(chrono::Utc::now()),
                ).await;
            }
        });

        // 并发处理所有任务
        let mut handles = Vec::new();
        
        for item in batch_items {
            let permit = semaphore.clone().acquire_owned().await
                .map_err(|e| AppError::Internal(format!("信号量错误：{}", e)))?;
            
            let executor = self.clone();
            let _batch_id = batch_id.clone();
            let completed_counter = completed.clone();
            let failed_counter = failed.clone();
            
            let handle = tokio::spawn(async move {
                let result = executor
                    .process_single_item(item.id.to_string(), item.task_id.to_string())
                    .await;
                
                match result {
                    Ok(_) => {
                        completed_counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                    Err(e) => {
                        error!(error = %e, "处理任务失败");
                        failed_counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                
                drop(permit);
                ()
            });
            
            handles.push(handle);
        }

        // 等待所有任务完成
        for handle in handles {
            let _ = handle.await;
        }

        // 等待进度监控任务完成
        let _ = progress_handle.await;

        // 统计最终结果
        let final_completed = completed.load(std::sync::atomic::Ordering::Relaxed);
        let final_failed = failed.load(std::sync::atomic::Ordering::Relaxed);

        // 更新最终状态
        let final_status = if final_failed > 0 { "failed" } else { "completed" };
        let error_message = if final_failed > 0 {
            Some(format!("{} 个任务失败", final_failed))
        } else {
            None
        };

        self.db.update_batch_task_status(
            batch_uuid,
            final_status.to_string(),
            total_items as i32,
            final_completed as i32,
            error_message,
            Some(chrono::Utc::now()),
        )
        .await
        .map_err(|e| AppError::Database(e))?;

        info!(
            completed = final_completed,
            failed = final_failed,
            "批量任务处理完成"
        );

        Ok(())
    }

    /// 处理单个项目（带重试机制）
    async fn process_single_item(
        &self,
        item_id: String,
        task_id: String,
    ) -> Result<()> {
        let mut last_error: Option<AppError> = None;
        
        for attempt in 1..=self.config.retry_count {
            debug!(task_id = %task_id, attempt = attempt, "尝试处理任务");
            
            match self.try_process_item(&item_id, &task_id).await {
                Ok(_) => {
                    info!(task_id = %task_id, "任务处理成功");
                    return Ok(());
                }
                Err(e) => {
                    warn!(
                        task_id = %task_id,
                        attempt = attempt,
                        error = %e,
                        "任务处理失败"
                    );
                    last_error = Some(e);
                    
                    if attempt < self.config.retry_count {
                        sleep(Duration::from_secs(self.config.retry_delay_secs)).await;
                    }
                }
            }
        }
        
        // 所有重试都失败
        if let Some(e) = last_error {
            error!(task_id = %task_id, error = %e, "任务处理最终失败");
            Err(e)
        } else {
            Err(AppError::Internal("未知错误".to_string()))
        }
    }

    /// 尝试处理项目
    async fn try_process_item(
        &self,
        item_id: &str,
        task_id: &str,
    ) -> Result<()> {
        use tokio::time::timeout;
        
        // 带超时的处理
        let task_uuid = task_id
            .parse::<Uuid>()
            .map_err(|_| AppError::Validation(format!("Invalid task_id: {}", task_id)))?;
        let process_future = crate::tasks::process_generation_task(&self.db, task_uuid);
        
        match timeout(Duration::from_secs(self.config.task_timeout_secs), process_future).await {
            Ok(result) => {
                result.map_err(|e| AppError::Internal(e))?;
                
                // 更新批处理项状态为成功
                self.db.update_batch_task_item_status(
                    item_id
                        .parse::<Uuid>()
                        .map_err(|_| AppError::Validation(format!("Invalid item_id: {}", item_id)))?,
                    "success".to_string(),
                )
                .await
                .map_err(|e| AppError::Database(e))?;
                
                Ok(())
            }
            Err(_) => {
                Err(AppError::Internal(format!(
                    "任务处理超时（{}秒）",
                    self.config.task_timeout_secs
                )))
            }
        }
    }
}

impl Clone for BatchExecutor {
    fn clone(&self) -> Self {
        Self {
            db: self.db.clone(),
            config: self.config.clone(),
        }
    }
}

/// 批量任务进度信息
#[derive(Debug, Clone)]
pub struct BatchProgress {
    pub batch_id: String,
    pub status: String,
    pub total: i32,
    pub completed: i32,
    pub failed: i32,
    pub progress_percent: f64,
    pub estimated_remaining_secs: Option<u64>,
}

/// 获取批量任务进度
pub async fn get_batch_progress(db: &Database, batch_id: String) -> Result<BatchProgress> {
    let batch_uuid = batch_id
        .parse::<Uuid>()
        .map_err(|_| AppError::Validation(format!("Invalid batch_id: {}", batch_id)))?;

    let batch = db.get_batch_task(batch_uuid)
        .await
        .map_err(|e| AppError::Database(e))?
        .ok_or_else(|| AppError::NotFound(format!("批量任务 {}", batch_id)))?;

    let processed = batch.completed_count;
    let progress_percent = if batch.total_count > 0 {
        (processed as f64 / batch.total_count as f64) * 100.0
    } else {
        0.0
    };

    // 估算剩余时间（基于当前完成速度）
    let estimated_remaining_secs = if batch.status == "running" && batch.completed_count > 0 {
        // 这里可以添加更复杂的估算逻辑
        None
    } else {
        None
    };

    Ok(BatchProgress {
        batch_id,
        status: batch.status,
        total: batch.total_count,
        completed: batch.completed_count,
        failed: 0,
        progress_percent,
        estimated_remaining_secs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_config_default() {
        let config = BatchConfig::default();
        assert_eq!(config.max_concurrency, 5);
        assert_eq!(config.task_timeout_secs, 300);
        assert_eq!(config.retry_count, 3);
    }
}
