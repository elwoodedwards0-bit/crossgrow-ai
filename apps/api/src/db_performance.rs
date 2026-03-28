use crate::db::Database;
use crate::error_handling::{AppError, Result};
use serde::Serialize;
use sqlx::FromRow;

/// 数据库性能统计
#[derive(Debug, Serialize, FromRow)]
pub struct DatabaseStats {
    pub total_tables: i64,
    pub total_indexes: i64,
    pub total_rows: i64,
    pub database_size: String,
}

/// 慢查询记录
#[derive(Debug, Serialize, FromRow)]
pub struct SlowQuery {
    pub query: String,
    pub executions: i64,
    pub total_time: f64,
    pub mean_time: f64,
    pub rows: i64,
}

/// 表大小信息
#[derive(Debug, Serialize, FromRow)]
pub struct TableSize {
    pub table_name: String,
    pub row_count: i64,
    pub size: String,
    pub index_size: String,
}

/// 索引使用统计
#[derive(Debug, Serialize, FromRow)]
pub struct IndexUsage {
    pub index_name: String,
    pub table_name: String,
    pub scans: i64,
    pub tuples_read: i64,
    pub tuples_fetched: i64,
}

/// 连接池统计
#[derive(Debug, Serialize)]
pub struct ConnectionPoolStats {
    pub max_connections: u32,
    pub active_connections: i64,
    pub idle_connections: i64,
    pub waiting_clients: i64,
}

/// 获取数据库基础统计
pub async fn get_database_stats(db: &Database) -> Result<DatabaseStats> {
    // 获取表数量
    let total_tables: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.tables 
         WHERE table_schema = 'public' AND table_type = 'BASE TABLE'"
    )
    .fetch_one(&db.pool)
    .await
    .map_err(|e| AppError::Database(e))?;
    
    // 获取索引数量
    let total_indexes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pg_indexes WHERE schemaname = 'public'"
    )
    .fetch_one(&db.pool)
    .await
    .map_err(|e| AppError::Database(e))?;
    
    // 获取总行数（估算）
    let total_rows: i64 = sqlx::query_scalar(
        "SELECT SUM(n_live_tup) FROM pg_stat_user_tables"
    )
    .fetch_one(&db.pool)
    .await
    .map_err(|e| AppError::Database(e))?;
    
    // 获取数据库大小
    let db_size_bytes: i64 = sqlx::query_scalar("SELECT pg_database_size(current_database())")
        .fetch_one(&db.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    let database_size = format_bytes(db_size_bytes);
    
    Ok(DatabaseStats {
        total_tables,
        total_indexes,
        total_rows,
        database_size,
    })
}

/// 获取表大小信息
pub async fn get_table_sizes(db: &Database) -> Result<Vec<TableSize>> {
    let query = r#"
        SELECT 
            relname as table_name,
            n_live_tup as row_count,
            pg_size_pretty(pg_total_relation_size(relid)) as size,
            pg_size_pretty(pg_indexes_size(relid)) as index_size
        FROM pg_stat_user_tables
        ORDER BY pg_total_relation_size(relid) DESC
    "#;
    
    let results = sqlx::query_as::<_, TableSize>(query)
        .fetch_all(&db.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    Ok(results)
}

/// 获取索引使用情况
pub async fn get_index_usage(db: &Database) -> Result<Vec<IndexUsage>> {
    let query = r#"
        SELECT 
            indexrelname as index_name,
            relname as table_name,
            idx_scan as scans,
            idx_tup_read as tuples_read,
            idx_tup_fetch as tuples_fetched
        FROM pg_stat_user_indexes
        ORDER BY idx_scan DESC
    "#;
    
    let results = sqlx::query_as::<_, IndexUsage>(query)
        .fetch_all(&db.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    Ok(results)
}

/// 获取未使用的索引（可以考虑删除）
pub async fn get_unused_indexes(db: &Database) -> Result<Vec<IndexUsage>> {
    let query = r#"
        SELECT 
            indexrelname as index_name,
            relname as table_name,
            idx_scan as scans,
            idx_tup_read as tuples_read,
            idx_tup_fetch as tuples_fetched
        FROM pg_stat_user_indexes
        WHERE idx_scan = 0
        ORDER BY pg_relation_size(indexrelid) DESC
    "#;
    
    let results = sqlx::query_as::<_, IndexUsage>(query)
        .fetch_all(&db.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    Ok(results)
}

/// 获取慢查询统计（需要开启 pg_stat_statements 扩展）
pub async fn get_slow_queries(db: &Database, limit: i32) -> Result<Vec<SlowQuery>> {
    // 注意：需要先安装 pg_stat_statements 扩展
    let query = r#"
        SELECT 
            query,
            calls as executions,
            total_exec_time as total_time,
            mean_exec_time as mean_time,
            rows
        FROM pg_stat_statements
        WHERE mean_exec_time > 1000  -- 平均执行时间超过 1 秒
        ORDER BY mean_exec_time DESC
        LIMIT $1
    "#;
    
    let results = sqlx::query_as::<_, SlowQuery>(query)
        .bind(limit)
        .fetch_all(&db.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    Ok(results)
}

/// 获取连接池统计
pub async fn get_connection_stats(db: &Database) -> Result<ConnectionPoolStats> {
    // 获取最大连接数
    let max_connections: i64 = sqlx::query_scalar("SHOW max_connections")
        .fetch_one(&db.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    // 获取活跃连接数
    let active_connections: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pg_stat_activity WHERE state = 'active'"
    )
    .fetch_one(&db.pool)
    .await
    .map_err(|e| AppError::Database(e))?;
    
    // 获取空闲连接数
    let idle_connections: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pg_stat_activity WHERE state = 'idle'"
    )
    .fetch_one(&db.pool)
    .await
    .map_err(|e| AppError::Database(e))?;
    
    // 获取等待的客户端数
    let waiting_clients: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pg_stat_activity WHERE wait_event_type = 'Lock'"
    )
    .fetch_one(&db.pool)
    .await
    .map_err(|e| AppError::Database(e))?;
    
    Ok(ConnectionPoolStats {
        max_connections: max_connections as u32,
        active_connections,
        idle_connections,
        waiting_clients,
    })
}

/// 获取表锁信息
#[derive(Debug, Serialize, FromRow)]
pub struct LockInfo {
    pub table_name: String,
    pub lock_type: String,
    pub mode: String,
    pub duration: String,
}

/// 获取当前锁信息
pub async fn get_current_locks(db: &Database) -> Result<Vec<LockInfo>> {
    let query = r#"
        SELECT 
            t.relname as table_name,
            l.locktype,
            l.mode,
            age(now(), pg_stat_activity.query_start) as duration
        FROM pg_locks l
        JOIN pg_stat_all_tables t ON l.relation = t.relid
        JOIN pg_stat_activity ON l.pid = pg_stat_activity.pid
        WHERE l.granted = true
        ORDER BY duration DESC
        LIMIT 20
    "#;
    
    let results = sqlx::query_as::<_, LockInfo>(query)
        .fetch_all(&db.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    Ok(results)
}

/// 分析建议
#[derive(Debug, Serialize)]
pub struct OptimizationSuggestion {
    pub category: String,
    pub priority: String, // HIGH, MEDIUM, LOW
    pub suggestion: String,
    pub expected_improvement: String,
}

/// 获取优化建议
pub async fn get_optimization_suggestions(db: &Database) -> Result<Vec<OptimizationSuggestion>> {
    let mut suggestions = Vec::new();
    
    // 检查未使用的索引
    let unused_indexes = get_unused_indexes(db).await?;
    if !unused_indexes.is_empty() {
        suggestions.push(OptimizationSuggestion {
            category: "索引".to_string(),
            priority: "MEDIUM".to_string(),
            suggestion: format!("发现 {} 个未使用的索引，可以考虑删除以减少写入开销", unused_indexes.len()),
            expected_improvement: "提升写入性能 5-10%".to_string(),
        });
    }
    
    // 检查表大小
    let table_sizes = get_table_sizes(db).await?;
    for table in table_sizes {
        if table.row_count > 1_000_000 {
            suggestions.push(OptimizationSuggestion {
                category: "分区".to_string(),
                priority: "HIGH".to_string(),
                suggestion: format!("表 {} 超过 100 万行，建议考虑分区", table.table_name),
                expected_improvement: "查询性能提升 50-80%".to_string(),
            });
        }
    }
    
    // 检查连接池
    let conn_stats = get_connection_stats(db).await?;
    if conn_stats.waiting_clients > 0 {
        suggestions.push(OptimizationSuggestion {
            category: "连接池".to_string(),
            priority: "HIGH".to_string(),
            suggestion: format!("有 {} 个客户端在等待锁，可能存在连接池瓶颈", conn_stats.waiting_clients),
            expected_improvement: "减少等待时间 30-50%".to_string(),
        });
    }
    
    // 检查是否需要 VACUUM
    let vacuum_needed: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM pg_stat_user_tables 
            WHERE n_dead_tup > n_live_tup * 0.2
        )"
    )
    .fetch_one(&db.pool)
    .await
    .unwrap_or(false);
    
    if vacuum_needed {
        suggestions.push(OptimizationSuggestion {
            category: "维护".to_string(),
            priority: "HIGH".to_string(),
            suggestion: "检测到死元组比例过高，建议执行 VACUUM ANALYZE".to_string(),
            expected_improvement: "查询性能提升 20-40%".to_string(),
        });
    }
    
    Ok(suggestions)
}

// Helper functions

fn format_bytes(bytes: i64) -> String {
    const KB: i64 = 1024;
    const MB: i64 = KB * 1024;
    const GB: i64 = MB * 1024;
    
    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

/// 执行数据库健康检查
pub async fn run_health_check(db: &Database) -> Result<HealthReport> {
    let stats = get_database_stats(db).await?;
    let table_sizes = get_table_sizes(db).await?;
    let index_usage = get_index_usage(db).await?;
    let conn_stats = get_connection_stats(db).await?;
    let suggestions = get_optimization_suggestions(db).await?;
    
    let health_score = calculate_health_score(&stats, &conn_stats, &suggestions);
    
    Ok(HealthReport {
        database_stats: stats,
        table_sizes,
        index_usage,
        connection_stats: conn_stats,
        suggestions,
        health_score,
    })
}

/// 健康报告
#[derive(Debug, Serialize)]
pub struct HealthReport {
    pub database_stats: DatabaseStats,
    pub table_sizes: Vec<TableSize>,
    pub index_usage: Vec<IndexUsage>,
    pub connection_stats: ConnectionPoolStats,
    pub suggestions: Vec<OptimizationSuggestion>,
    pub health_score: u8, // 0-100
}

fn calculate_health_score(
    _stats: &DatabaseStats,
    conn_stats: &ConnectionPoolStats,
    suggestions: &[OptimizationSuggestion],
) -> u8 {
    let mut score = 100i16;
    
    // 高优先级建议扣分
    let high_priority = suggestions.iter().filter(|s| s.priority == "HIGH").count();
    score -= (high_priority as i16) * 10;
    
    // 中优先级建议扣分
    let medium_priority = suggestions.iter().filter(|s| s.priority == "MEDIUM").count();
    score -= (medium_priority as i16) * 5;
    
    // 连接等待扣分
    if conn_stats.waiting_clients > 0 {
        score -= 10;
    }
    
    // 确保分数在 0-100 之间
    score.max(0).min(100) as u8
}
