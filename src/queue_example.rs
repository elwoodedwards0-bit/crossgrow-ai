// Redis 队列使用示例

use crate::queue::{TaskQueue, QueueTask, TaskPriority};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. 创建队列
    let queue = TaskQueue::new("redis://127.0.0.1/", "generation_tasks")
        .await
        .expect("Failed to create queue");

    // 2. 添加普通任务
    let task = QueueTask::new(
        "task-1".to_string(),
        "generation".to_string(),
        serde_json::json!({"product_id": "123"}),
    );
    queue.push(task).await?;

    // 3. 添加高优先级任务
    let high_priority_task = QueueTask::new(
        "task-2".to_string(),
        "generation".to_string(),
        serde_json::json!({"product_id": "456"}),
    )
    .with_priority(TaskPriority::High);
    queue.push(high_priority_task).await?;

    // 4. 添加延迟任务（5 秒后执行）
    let delayed_task = QueueTask::new(
        "task-3".to_string(),
        "generation".to_string(),
        serde_json::json!({"product_id": "789"}),
    )
    .with_delay(5); // 5 秒延迟
    queue.push(delayed_task).await?;

    // 5. 添加紧急任务
    let critical_task = QueueTask::new(
        "task-4".to_string(),
        "generation".to_string(),
        serde_json::json!({"product_id": "urgent"}),
    )
    .with_priority(TaskPriority::Critical);
    queue.push(critical_task).await?;

    // 6. 获取队列长度
    let total_tasks = queue.length().await?;
    println!("Total tasks in queue: {}", total_tasks);

    // 7. 获取延迟任务数量
    let delayed_count = queue.delayed_count().await?;
    println!("Delayed tasks: {}", delayed_count);

    // 8. 启动任务处理器（带重试和死信队列）
    // 这会在后台持续运行
    // process_tasks(&queue, &db).await?;

    Ok(())
}

// 高级用法：自定义重试策略
async fn example_with_custom_retry() {
    let queue = TaskQueue::new("redis://127.0.0.1/", "tasks").await.unwrap();
    
    // 创建一个带自定义重试次数的任务
    let mut task = QueueTask::new(
        "task-with-retry".to_string(),
        "export".to_string(),
        serde_json::json!({"format": "png"}),
    );
    task.max_retries = 5; // 最多重试 5 次
    task.priority = TaskPriority::High;
    
    queue.push(task).await.unwrap();
}

// 检查死信队列
async fn check_dead_letter_queue() {
    let queue = TaskQueue::new("redis://127.0.0.1/", "tasks").await.unwrap();
    
    let dead_letter_count = queue.dead_letter_count().await.unwrap();
    println!("Dead letter tasks: {}", dead_letter_count);
    
    if dead_letter_count > 0 {
        // 可以手动处理死信队列中的任务
        // 例如：重新推送、记录日志、发送告警等
    }
}
