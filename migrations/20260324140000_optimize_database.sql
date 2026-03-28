-- Database Performance Optimization
-- Created: 2026-03-24
-- Goal: Improve query performance, optimize indexes, enhance connection pool configuration

-- ========================================
-- 1. Composite Index Optimization
-- ========================================

-- User-related queries
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
CREATE INDEX IF NOT EXISTS idx_users_created_at ON users(created_at);

-- Product multi-dimensional queries
CREATE INDEX IF NOT EXISTS idx_products_user_category ON products(user_id, category);
CREATE INDEX IF NOT EXISTS idx_products_user_created ON products(user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_products_brand ON products(brand_id) WHERE brand_id IS NOT NULL;

-- Creative strategy queries
CREATE INDEX IF NOT EXISTS idx_creative_strategies_product_user ON creative_strategies(product_id, user_id);
CREATE INDEX IF NOT EXISTS idx_creative_strategies_created ON creative_strategies(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_creative_strategies_score ON creative_strategies(score DESC) WHERE score > 0;

-- Task queries (high-frequency)
CREATE INDEX IF NOT EXISTS idx_generation_tasks_user_status ON generation_tasks(user_id, status);
CREATE INDEX IF NOT EXISTS idx_generation_tasks_user_created ON generation_tasks(user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_generation_tasks_type_status ON generation_tasks(type, status);
CREATE INDEX IF NOT EXISTS idx_generation_tasks_retry ON generation_tasks(retry_count) WHERE retry_count > 3;

-- Asset queries
CREATE INDEX IF NOT EXISTS idx_assets_task_version ON assets(task_id, version);
CREATE INDEX IF NOT EXISTS idx_assets_type_locale ON assets(type, locale);
CREATE INDEX IF NOT EXISTS idx_assets_created ON assets(created_at DESC);

-- Template queries
CREATE INDEX IF NOT EXISTS idx_prompt_templates_type_status ON prompt_templates(type, status);
CREATE INDEX IF NOT EXISTS idx_template_versions_template ON template_versions(template_id, version DESC);

-- 批量任务查询优化
CREATE INDEX IF NOT EXISTS idx_batch_tasks_status_created ON batch_tasks(status, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_batch_task_items_status ON batch_task_items(status) WHERE status != 'success';

-- ========================================
-- 2. 部分索引（Partial Indexes）- 针对特定查询模式
-- ========================================

-- 只索引未完成的任务（减少索引大小，提高查询速度）
CREATE INDEX IF NOT EXISTS idx_generation_tasks_pending ON generation_tasks(status) 
    WHERE status IN ('pending', 'running');

-- 只索引高价值反馈（CTR/CVR 有数据的记录）
CREATE INDEX IF NOT EXISTS idx_feedback_with_metrics ON feedback_records(ctr, cvr) 
    WHERE ctr IS NOT NULL OR cvr IS NOT NULL;

-- 只索引活跃的 API 凭证
CREATE INDEX IF NOT EXISTS idx_api_credentials_active ON api_credentials(provider) 
    WHERE updated_at > CURRENT_TIMESTAMP - INTERVAL '90 days';

-- ========================================
-- 3. 表达式索引（Expression Indexes）- 优化复杂查询
-- ========================================

-- JSONB 字段索引（加速 JSON 查询）
CREATE INDEX IF NOT EXISTS idx_products_sell_points_gin ON products USING GIN (sell_points);
CREATE INDEX IF NOT EXISTS idx_generation_tasks_input_gin ON generation_tasks USING GIN (input);
CREATE INDEX IF NOT EXISTS idx_generation_tasks_output_gin ON generation_tasks USING GIN (output) 
    WHERE output IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_feedback_metadata_gin ON feedback_records USING GIN (metadata) 
    WHERE metadata IS NOT NULL;

-- 文本搜索索引（如果未来需要全文搜索）
-- CREATE INDEX IF NOT EXISTS idx_products_name_trgm ON products USING gin (name gin_trgm_ops);

-- ========================================
-- 4. 覆盖索引（Covering Indexes）- 避免回表查询
-- ========================================

-- 常用查询的覆盖索引（包含 SELECT 的所有字段）
CREATE INDEX IF NOT EXISTS idx_products_list ON products(user_id, created_at DESC) 
    INCLUDE (name, category, link);

CREATE INDEX IF NOT EXISTS idx_assets_list ON assets(task_id, created_at DESC) 
    INCLUDE (type, url, size, aspect_ratio);

-- ========================================
-- 5. 物化视图（Materialized Views）- 预计算复杂聚合
-- ========================================

-- 用户每日统计视图
CREATE MATERIALIZED VIEW IF NOT EXISTS mv_user_daily_stats AS
SELECT 
    DATE(g.created_at) as stat_date,
    g.user_id,
    COUNT(*) FILTER (WHERE g.type = 'image') as image_count,
    COUNT(*) FILTER (WHERE g.type = 'video') as video_count,
    COUNT(*) FILTER (WHERE g.status = 'success') as success_count,
    COUNT(*) FILTER (WHERE g.status = 'failed') as failed_count,
    AVG(EXTRACT(EPOCH FROM (g.output->>'processing_time')::numeric)) FILTER (WHERE g.output IS NOT NULL) as avg_processing_time
FROM generation_tasks g
GROUP BY DATE(g.created_at), g.user_id
WITH DATA;

-- 为物化视图创建索引
CREATE UNIQUE INDEX IF NOT EXISTS idx_mv_user_daily_stats ON mv_user_daily_stats(stat_date, user_id);

-- 产品表现统计视图
CREATE MATERIALIZED VIEW IF NOT EXISTS mv_product_performance AS
SELECT 
    p.id as product_id,
    p.name as product_name,
    p.category,
    COUNT(DISTINCT gt.id) as total_tasks,
    COUNT(DISTINCT a.id) as total_assets,
    COUNT(DISTINCT f.id) as total_feedback,
    AVG(f.ctr) as avg_ctr,
    AVG(f.cvr) as avg_cvr
FROM products p
LEFT JOIN generation_tasks gt ON p.id = gt.product_id
LEFT JOIN assets a ON gt.id = a.task_id
LEFT JOIN feedback_records f ON a.id = f.asset_id
GROUP BY p.id, p.name, p.category;

CREATE UNIQUE INDEX IF NOT EXISTS idx_mv_product_performance ON mv_product_performance(product_id);

-- ========================================
-- 6. 查询优化建议注释
-- ========================================

/*
-- 使用物化视图替代复杂聚合查询
SELECT * FROM mv_user_daily_stats 
WHERE user_id = $1 AND stat_date >= $2 
ORDER BY stat_date DESC;

-- 使用覆盖索引避免回表
SELECT name, category, link FROM products 
WHERE user_id = $1 ORDER BY created_at DESC LIMIT 10;

-- 使用部分索引减少扫描范围
SELECT * FROM generation_tasks 
WHERE status = 'pending' ORDER BY created_at ASC LIMIT 10;

-- 使用 JSONB 索引加速嵌套查询
SELECT * FROM products 
WHERE sell_points @> '[{"key": "quality"}]'::jsonb;
*/

-- ========================================
-- 7. 连接池优化配置建议
-- ========================================

/*
-- PostgreSQL 连接池参数建议（在 postgresql.conf 中配置）

-- 最大连接数（根据服务器核心数调整）
max_connections = 200

-- 共享缓冲区（建议为系统 RAM 的 25%）
shared_buffers = 2GB

-- 有效缓存（建议为系统 RAM 的 50-75%）
effective_cache_size = 6GB

-- 工作内存（单个查询操作的内存）
work_mem = 64MB

-- 维护工作内存
maintenance_work_mem = 512MB

-- 检查点配置
checkpoint_completion_target = 0.9
checkpoint_timeout = 10min

-- WAL 配置
wal_buffers = 64MB
min_wal_size = 1GB
max_wal_size = 4GB

-- 并行查询
max_parallel_workers_per_gather = 4
max_parallel_workers = 8
max_parallel_maintenance_workers = 4

-- 异步提交（提高写入性能，但有数据丢失风险）
synchronous_commit = on

-- 自动真空配置
autovacuum = on
autovacuum_max_workers = 3
autovacuum_naptime = 1min
autovacuum_vacuum_threshold = 50
autovacuum_analyze_threshold = 50
*/

-- ========================================
-- 8. 应用层连接池配置（Rust SQLx）
-- ========================================

/*
// 在 apps/api/src/db.rs 中配置 PgPoolOptions

let pool = PgPoolOptions::new()
    .max_connections(10)              // 最大连接数
    .min_connections(2)               // 最小空闲连接
    .connect_timeout(Duration::from_secs(30))  // 连接超时
    .idle_timeout(Duration::from_secs(600))    // 空闲连接回收
    .max_lifetime(Duration::from_secs(1800))   // 连接最大生命周期
    .acquire_timeout(Duration::from_secs(10))  // 获取连接超时
    .connect(&database_url).await?;

// 性能监控建议：
// - 定期查看 pg_stat_activity 监控活跃连接
// - 查看 pg_stat_database 监控数据库性能
// - 使用 EXPLAIN ANALYZE 分析慢查询
*/

-- ========================================
-- 9. 慢查询日志配置
-- ========================================

/*
-- 在 postgresql.conf 中开启慢查询日志

log_min_duration_statement = 1000  -- 记录超过 1 秒的查询
log_checkpoints = on               -- 记录检查点信息
log_connections = on               -- 记录连接事件
log_disconnections = on            -- 记录断开连接
log_lock_waits = on                -- 记录锁等待
log_temp_files = 0                 -- 记录临时文件使用

-- 日志格式
log_line_prefix = '%t [%p]: [%l-1] user=%u,db=%d,app=%a,client=%h '
*/

-- ========================================
-- 10. 统计信息更新
-- ========================================

-- 更新所有表的统计信息（帮助查询优化器做出更好决策）
ANALYZE users;
ANALYZE brand_profiles;
ANALYZE products;
ANALYZE creative_strategies;
ANALYZE prompt_templates;
ANALYZE template_versions;
ANALYZE generation_tasks;
ANALYZE assets;
ANALYZE feedback_records;
ANALYZE api_credentials;
ANALYZE batch_tasks;
ANALYZE batch_task_items;

-- 刷新物化视图
REFRESH MATERIALIZED VIEW mv_user_daily_stats;
REFRESH MATERIALIZED VIEW mv_product_performance;

-- ========================================
-- 完成提示
-- ========================================

DO $$
BEGIN
    RAISE NOTICE '数据库性能优化完成！';
    RAISE NOTICE '- 已创建复合索引、部分索引、表达式索引';
    RAISE NOTICE '- 已创建物化视图用于预计算';
    RAISE NOTICE '- 已更新所有表的统计信息';
    RAISE NOTICE '建议：定期检查慢查询日志并优化';
END $$;
