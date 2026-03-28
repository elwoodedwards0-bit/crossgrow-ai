use redis::{Client, RedisError, aio::MultiplexedConnection as Connection, AsyncCommands};
use crate::db::Database;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;

/// 任务优先级
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaskPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

impl Default for TaskPriority {
    fn default() -> Self {
        TaskPriority::Normal
    }
}

/// 队列任务结构
#[derive(Clone, Serialize, Deserialize)]
pub struct QueueTask {
    pub id: String,
    pub task_type: String,
    pub payload: serde_json::Value,
    #[serde(default)]
    pub priority: TaskPriority,
    #[serde(default)]
    pub max_retries: u32,
    #[serde(default)]
    pub retry_count: u32,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub delay_until: Option<i64>, // 延迟执行时间戳
}

impl QueueTask {
    pub fn new(id: String, task_type: String, payload: serde_json::Value) -> Self {
        Self {
            id,
            task_type,
            payload,
            priority: TaskPriority::default(),
            max_retries: 3,
            retry_count: 0,
            created_at: chrono::Utc::now().timestamp(),
            delay_until: None,
        }
    }

    pub fn with_priority(mut self, priority: TaskPriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_delay(mut self, delay_seconds: u64) -> Self {
        self.delay_until = Some(chrono::Utc::now().timestamp() + delay_seconds as i64);
        self
    }

    pub fn is_ready(&self) -> bool {
        match self.delay_until {
            Some(until) => chrono::Utc::now().timestamp() >= until,
            None => true,
        }
    }
}

/// 任务队列管理器
pub struct TaskQueue {
    client: Client,
    queue_name: String,
    priority_queue_prefix: String,
    delayed_queue_name: String,
    dead_letter_queue_name: String,
}

impl TaskQueue {
    /// 创建新的任务队列
    pub async fn new(redis_url: &str, queue_name: &str) -> Result<Self, RedisError> {
        let client = Client::open(redis_url)?;
        Ok(Self {
            client,
            queue_name: queue_name.to_string(),
            priority_queue_prefix: format!("{}_priority", queue_name),
            delayed_queue_name: format!("{}_delayed", queue_name),
            dead_letter_queue_name: format!("{}_dead_letter", queue_name),
        })
    }

    /// 获取 Redis 连接
    async fn get_connection(&self) -> Result<Connection, RedisError> {
        self.client.get_multiplexed_tokio_connection().await
    }

    /// 推送任务到队列（支持优先级）
    pub async fn push(&self, task: QueueTask) -> Result<(), RedisError> {
        let serialized = serde_json::to_string(&task)
            .map_err(|e| redis::RedisError::from((redis::ErrorKind::IoError, "Failed to serialize task", e.to_string())))?;
        
        // 检查是否有延迟
        if let Some(delay_until) = task.delay_until {
            // 添加到延迟队列
            let mut conn = self.get_connection().await?;
            conn.zadd::<_, _, _, ()>(&self.delayed_queue_name, &serialized, delay_until).await?;
        } else {
            // 根据优先级添加到不同的队列
            let mut conn = self.get_connection().await?;
            let queue_key = match task.priority {
                TaskPriority::Critical => format!("{}_critical", self.priority_queue_prefix),
                TaskPriority::High => format!("{}_high", self.priority_queue_prefix),
                TaskPriority::Normal => self.queue_name.clone(),
                TaskPriority::Low => format!("{}_low", self.priority_queue_prefix),
            };
            
            redis::AsyncCommands::lpush::<_, _, ()>(&mut conn, queue_key.as_str(), &serialized).await?;
        }
        
        Ok(())
    }

    pub async fn push_batch(&self, tasks: Vec<QueueTask>) -> Result<(), RedisError> {
        for task in tasks {
            self.push(task).await?;
        }
        Ok(())
    }

    /// 从队列弹出任务（按优先级顺序）
    pub async fn pop(&self) -> Result<Option<QueueTask>, RedisError> {
        let mut conn = self.get_connection().await?;
        
        // 首先检查延迟队列中是否有就绪的任务
        self.process_delayed_queue(&mut conn).await?;
        
        // 按优先级顺序尝试从各个队列获取任务
        let priority_queues = vec![
            format!("{}_critical", self.priority_queue_prefix),
            format!("{}_high", self.priority_queue_prefix),
            self.queue_name.clone(),
            format!("{}_low", self.priority_queue_prefix),
        ];
        
        for queue in priority_queues {
            let result: Option<(String, String)> = redis::AsyncCommands::brpop(&mut conn, queue.as_str(), 1.0).await?;
            
            if let Some((_, serialized)) = result {
                match serde_json::from_str::<QueueTask>(&serialized) {
                    Ok(task) => return Ok(Some(task)),
                    Err(e) => {
                        eprintln!("Failed to deserialize task: {}", e);
                        continue;
                    }
                }
            }
        }
        
        Ok(None)
    }

    /// 处理延迟队列，将就绪的任务移到主队列
    async fn process_delayed_queue(&self, conn: &mut Connection) -> Result<(), RedisError> {
        let now = chrono::Utc::now().timestamp();
        
        // 获取所有已就绪的延迟任务
        let ready_tasks: Vec<String> = conn.zrangebyscore(&self.delayed_queue_name, 0, now).await?;
        
        if !ready_tasks.is_empty() {
            // 从延迟队列中移除
            conn.zrem::<_, _, ()>(&self.delayed_queue_name, ready_tasks.as_slice()).await?;
            
            // 添加到主队列
            for task_data in ready_tasks {
                if let Ok(task) = serde_json::from_str::<QueueTask>(&task_data) {
                    let queue_key = match task.priority {
                        TaskPriority::Critical => format!("{}_critical", self.priority_queue_prefix),
                        TaskPriority::High => format!("{}_high", self.priority_queue_prefix),
                        TaskPriority::Normal => self.queue_name.clone(),
                        TaskPriority::Low => format!("{}_low", self.priority_queue_prefix),
                    };
                    
                    let serialized = serde_json::to_string(&task)
                        .map_err(|e| redis::RedisError::from((redis::ErrorKind::IoError, "Failed to serialize task", e.to_string())))?;
                    redis::AsyncCommands::lpush::<_, _, ()>(conn, queue_key.as_str(), serialized).await?;
                }
            }
        }
        
        Ok(())
    }

    /// 将失败任务移入死信队列
    pub async fn move_to_dead_letter(&self, task: QueueTask) -> Result<(), RedisError> {
        let serialized = serde_json::to_string(&task)
            .map_err(|e| redis::RedisError::from((redis::ErrorKind::IoError, "Failed to serialize task", e.to_string())))?;
        let mut conn = self.get_connection().await?;
        
        redis::AsyncCommands::lpush::<_, _, ()>(&mut conn, self.dead_letter_queue_name.as_str(), &serialized).await?;
        
        Ok(())
    }

    /// 获取队列长度（所有优先级队列的总和）
    pub async fn length(&self) -> Result<usize, RedisError> {
        let mut conn = self.get_connection().await?;
        let mut total = 0;
        
        let queues = vec![
            format!("{}_critical", self.priority_queue_prefix),
            format!("{}_high", self.priority_queue_prefix),
            self.queue_name.clone(),
            format!("{}_low", self.priority_queue_prefix),
        ];
        
        for queue in queues {
            let len: usize = redis::AsyncCommands::llen(&mut conn, queue).await?;
            total += len;
        }
        
        Ok(total)
    }

    /// 获取延迟队列中的任务数量
    pub async fn delayed_count(&self) -> Result<usize, RedisError> {
        let mut conn = self.get_connection().await?;
        let count: usize = redis::AsyncCommands::zcard(&mut conn, self.delayed_queue_name.as_str()).await?;
        Ok(count)
    }

    /// 获取死信队列中的任务数量
    pub async fn dead_letter_count(&self) -> Result<usize, RedisError> {
        let mut conn = self.get_connection().await?;
        let count: usize = redis::AsyncCommands::llen(&mut conn, self.dead_letter_queue_name.as_str()).await?;
        Ok(count)
    }
}

/// 重试机制：指数退避
fn calculate_backoff(retry_count: u32, base_delay: u64) -> Duration {
    let delay = base_delay * 2u64.pow(retry_count);
    let max_delay = 3600; // 最大 1 小时
    Duration::from_secs(delay.min(max_delay))
}

/// 处理任务（带重试和错误处理）
pub async fn process_tasks(queue: &TaskQueue, db: &Database) -> Result<(), String> {
    tracing::info!("Starting task processor...");
    
    loop {
        match queue.pop().await {
            Ok(Some(task)) => {
                tracing::info!(task_id = %task.id, task_type = %task.task_type, "Processing task");
                
                let task_result = match task.task_type.as_str() {
                    "generation" => {
                        let task_uuid = task
                            .id
                            .parse::<uuid::Uuid>()
                            .map_err(|_| format!("Invalid task id for generation: {}", task.id))?;
                        crate::tasks::process_generation_task(db, task_uuid).await
                    }
                    "image_export" => {
                        // TODO: 实现图片导出
                        Ok(())
                    }
                    "video_export" => {
                        // TODO: 实现视频导出
                        Ok(())
                    }
                    _ => {
                        let error = format!("Unknown task type: {}", task.task_type);
                        tracing::error!(task_type = %task.task_type, "{}", error);
                        Err(error)
                    }
                };
                
                match task_result {
                    Ok(_) => {
                        tracing::info!(task_id = %task.id, "Task completed successfully");
                    }
                    Err(e) => {
                        tracing::error!(task_id = %task.id, error = %e, "Task failed");
                        
                        // 检查是否需要重试
                        if task.retry_count < task.max_retries {
                            let mut retry_task = task.clone();
                            retry_task.retry_count += 1;
                            
                            // 计算延迟时间（指数退避）
                            let backoff = calculate_backoff(retry_task.retry_count, 5);
                            retry_task = retry_task.with_delay(backoff.as_secs());
                            
                            tracing::warn!(
                                task_id = %task.id,
                                retry_count = retry_task.retry_count,
                                max_retries = task.max_retries,
                                "Retrying task with backoff {:?}",
                                backoff
                            );
                            
                            if let Err(push_err) = queue.push(retry_task).await {
                                tracing::error!(error = %push_err, "Failed to push retry task");
                            }
                        } else {
                            // 超过最大重试次数，移入死信队列
                            tracing::error!(
                                task_id = %task.id,
                                max_retries = task.max_retries,
                                "Task exceeded max retries, moving to dead letter queue"
                            );
                            
                            if let Err(dlq_err) = queue.move_to_dead_letter(task).await {
                                tracing::error!(error = %dlq_err, "Failed to move task to dead letter queue");
                            }
                        }
                    }
                }
            }
            Ok(None) => {
                // 队列为空，短暂等待
                sleep(Duration::from_millis(100)).await;
            }
            Err(e) => {
                tracing::error!(error = %e, "Error getting task from queue");
                sleep(Duration::from_secs(5)).await;
            }
        }
    }
}
