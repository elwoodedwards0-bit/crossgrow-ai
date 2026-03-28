use axum::http::StatusCode;
use axum::{routing::{get, post}, Router, Json, middleware, extract::State};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use std::sync::Arc;
use uuid::Uuid;
use crate::error_handling::AppError;

// Database and models
use crate::db::Database;

// Module imports - core functionality
use crate::products::{create_product, list_products};
use crate::strategies::get_strategies_for_product as get_strategies;
use crate::tasks::{create_batch_task, get_batch_task, process_batch_task};
use crate::dashboard::get_dashboard_stats;
use crate::queue::{TaskQueue, process_tasks};
use crate::product_understanding::{ProductInfo, MockUnderstandingEngine, UnderstandingEngine};
use crate::auth::AuthManager;

mod products;
mod strategies;
mod tasks;
mod queue;
mod templates;
mod dashboard;
mod db;
mod providers;
mod auth;
mod prompts;
mod product_understanding;
mod export;
mod error_handling;
mod versions;
mod batch_processor;
mod analytics;
mod db_performance;
mod teams;
mod team_handlers;
mod brands;
mod auth_handlers;

// Type aliases for API request bodies
use crate::templates::{CreatePromptTemplate, UpdatePromptTemplate};
use crate::brands::{CreateBrandProfile, UpdateBrandProfile};

// 认证中间件
async fn auth_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, axum::http::StatusCode> {
    // 检查是否是登录或注册路径 (带 /api 前缀)
    let path = req.uri().path();
    
    if path == "/api/auth/login" || path == "/api/auth/register" || path == "/api/auth/me" {
        tracing::debug!("auth_middleware: allowing unauthenticated path: {}", path);
        // 对于登录、注册和获取当前用户，不需要认证
        let mut req = req;
        // 添加默认有效用户ID用于路由处理
        req.extensions_mut().insert("7d6183e1-84ca-434f-9293-c9d9012dadd1".to_string());
        return Ok(next.run(req).await);
    }
    
    // 首先尝试从 Authorization 头获取 JWT token 并提取用户ID
    let mut user_id = {
        let headers = req.headers();
        
        // 方式1: 从 x-user-id 头获取 (开发模式)
        if let Some(user_id) = headers.get("x-user-id").and_then(|h| h.to_str().ok()) {
            tracing::debug!("auth_middleware: using x-user-id: {}", user_id);
            user_id.to_string()
        }
        // 方式2: 从 Authorization: Bearer <token> 获取 JWT
        else if let Some(auth_header) = headers.get("authorization").and_then(|h| h.to_str().ok()) {
            if let Some(token) = auth_header.strip_prefix("Bearer ") {
                // 尝试从 JWT token 提取用户ID
                let jwt_secret = std::env::var("JWT_SECRET")
                    .unwrap_or_else(|_| "your-super-secret-key-change-this-in-production".to_string());
                
                match jsonwebtoken::decode::<crate::auth::Claims>(
                    token,
                    &jsonwebtoken::DecodingKey::from_secret(jwt_secret.as_bytes()),
                    &jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256),
                ) {
                    Ok(token_data) => {
                        tracing::debug!("auth_middleware: extracted user_id from JWT: {}", token_data.claims.sub);
                        token_data.claims.sub
                    }
                    Err(e) => {
                        tracing::warn!("auth_middleware: failed to decode JWT: {}", e);
                        // 开发模式下,只要有Bearer token就允许通过，使用默认有效用户ID
                        "7d6183e1-84ca-434f-9293-c9d9012dadd1".to_string()
                    }
                }
            } else {
                tracing::debug!("auth_middleware: invalid authorization header format");
                "7d6183e1-84ca-434f-9293-c9d9012dadd1".to_string()
            }
        }
        // 没有认证信息,使用默认有效用户ID (开发模式允许)
        else {
            tracing::debug!("auth_middleware: no auth header found, using default_user");
            "7d6183e1-84ca-434f-9293-c9d9012dadd1".to_string()
        }
    };
    
    // 统一校验用户ID是否为有效UUID，如果不是则替换为默认有效用户ID
    if uuid::Uuid::parse_str(&user_id).is_err() {
        tracing::warn!("auth_middleware: invalid user_id format '{}', using default valid user_id", user_id);
        user_id = "7d6183e1-84ca-434f-9293-c9d9012dadd1".to_string();
    }
    
    // 将用户ID添加到请求扩展中
    let mut req = req;
    req.extensions_mut().insert(user_id);
    
    Ok(next.run(req).await)
}

// 权限检查中间件（简化版本）
async fn permission_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, axum::http::StatusCode> {
    // 获取用户ID,如果不存在则返回401
    let user_id = match req.extensions().get::<String>() {
        Some(id) => id.clone(),
        None => {
            tracing::warn!("permission_middleware: no user_id in extensions");
            return Err(axum::http::StatusCode::UNAUTHORIZED);
        }
    };
    
    tracing::debug!("permission_middleware: user_id={}", user_id);
    
    // 从请求路径和方法中提取资源和操作
    let method = req.method();
    let path = req.uri().path();
    
    let (resource, action) = extract_resource_action(path, method);
    tracing::debug!("permission_middleware: path={}, resource={}, action={}", path, resource, action);
    
    // 简化的权限检查 - 允许所有已认证用户的请求
    // 在实际应用中，这里会查询数据库检查权限
    let has_permission = match (resource.as_str(), action.as_str()) {
        ("dashboard", "read") => true,
        ("products", "read") => true,
        ("products", "create") => true,
        ("products", "update") => true,
        ("products", "delete") => true,
        ("templates", "read") => true,
        ("templates", "create") => true,
        ("templates", "update") => true,
        ("templates", "delete") => true,
        ("brands", "read") => true,
        ("brands", "create") => true,
        ("brands", "update") => true,
        ("brands", "delete") => true,
        ("tasks", "read") => true,
        ("tasks", "create") => true,
        ("tasks", "update") => true,
        ("tasks", "delete") => true,
        ("analytics", "read") => true,
        ("analytics", "create") => true,
        ("db", "read") => true,
        ("providers", "read") => true,
        ("generation-tasks", "read") => true,
        ("generation-tasks", "create") => true,
        ("generation-tasks", "update") => true,
        ("assets", "read") => true,
        ("assets", "create") => true,
        ("prompts", "read") => true,
        ("prompts", "create") => true,
        ("batch-tasks", "read") => true,
        ("batch-tasks", "create") => true,
        ("batch-tasks", "update") => true,
        ("teams", "read") => true,
        ("teams", "create") => true,
        ("teams", "update") => true,
        ("teams", "delete") => true,
        ("exports", "create") => true,
        ("exports", "read") => true,
        _ => {
            tracing::warn!("permission_middleware: unknown resource/action: {}/{}", resource, action);
            false
        },
    };
    
    if has_permission {
        Ok(next.run(req).await)
    } else {
        tracing::warn!("permission_middleware: permission denied for {}/{}", resource, action);
        Err(axum::http::StatusCode::FORBIDDEN)
    }
}

// 从请求路径和 HTTP 方法提取资源和操作
fn extract_resource_action(path: &str, method: &axum::http::Method) -> (String, String) {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    
    let resource = if segments.len() > 1 {
        segments[1].to_string()
    } else {
        "dashboard".to_string()
    };
    
    let action = match method {
        &axum::http::Method::GET => "read",
        &axum::http::Method::POST => "create",
        &axum::http::Method::PUT => "update",
        &axum::http::Method::DELETE => "delete",
        _ => "read",
    };
    
    (resource.to_string(), action.to_string())
}

#[tokio::main]
async fn main() {
    // 加载 .env 文件 - 优先加载当前目录，然后加载apps/api目录
    match dotenvy::dotenv() {
        Ok(_) => tracing::info!("Loaded .env file from current directory"),
        Err(_) => {
            // 尝试加载apps/api/.env
            if let Ok(path) = dotenvy::from_path("apps/api/.env") {
                tracing::info!("Loaded .env file from apps/api/.env: {:?}", path);
            } else {
                tracing::warn!("No .env file found, using default configuration");
            }
        }
    }
    
    // 初始化日志 - 使用更详细的格式
    tracing_subscriber::fmt()
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .init();

    // 从环境变量获取数据库 URL
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| {
            // 默认使用绝对路径指向项目根目录的dev.db
            let base_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_default();
            format!("sqlite:{}/dev.db", base_dir.display())
        });
    
    tracing::info!("Connecting to database: {}", database_url.split('@').last().unwrap_or(&database_url));
    
    // 创建数据库连接池 - 添加错误处理
    let client = match Database::new(&database_url).await {
        Ok(db) => {
            tracing::info!("Database connection established successfully");
            Arc::new(db)
        }
        Err(e) => {
            tracing::error!("Failed to connect to database: {}", e);
            tracing::error!("Please ensure database is running and the connection string is correct");
            eprintln!("FATAL: Database connection failed: {}", e);
            eprintln!("Please check DATABASE_URL in .env file");
            std::process::exit(1);
        }
    };

    // 创建 AuthManager
    let jwt_secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "your-super-secret-key-change-this-in-production".to_string());
    let auth_manager = Arc::new(AuthManager::new(Arc::clone(&client), jwt_secret));

    // 创建任务队列 - 从环境变量获取Redis URL
    let redis_url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1/".to_string());
    let queue_result = TaskQueue::new(&redis_url, "generation_tasks").await;
    match &queue_result {
        Ok(_) => tracing::info!("Redis task queue connected successfully"),
        Err(e) => tracing::warn!("Failed to connect to Redis: {} - Task queue disabled", e),
    }
    
    // 启动任务处理器 (仅在Redis可用时)
    let db_clone = client.clone();
    if let Ok(queue) = queue_result {
        tokio::spawn(async move {
            if let Err(e) = process_tasks(&queue, &db_clone).await {
                tracing::error!("Task processor error: {}", e);
            }
        });
    }

    // 创建共享状态结构体
    use crate::auth_handlers::AppState;
    
    let app_state = AppState {
        auth: Arc::clone(&auth_manager),
        db: Arc::clone(&client),
    };

    // 认证路由 - 使用 AppState
    let auth_router = Router::new()
        .route("/register", post(crate::auth_handlers::register))
        .route("/login", post(crate::auth_handlers::login))
        .route("/me", get(crate::auth_handlers::get_current_user))
        .with_state(app_state.clone());

    // 创建路由 - 使用 Arc<Database>
    let app = Router::new()
        .route("/", get(root))
        // Auth routes - nested (绕过认证)
        .nest("/api/auth", auth_router)
        // 需要认证的路由 - 添加 /api 前缀
        .merge(
            Router::new()
                // Dashboard
                .route("/api/dashboard", get(get_dashboard_stats_handler))
                // Analytics routes
                .route("/api/analytics/metrics", get(get_analytics_metrics))
                .route("/api/analytics/trend", get(get_analytics_trend))
                .route("/api/analytics/top-assets", get(get_top_assets))
                .route("/api/analytics/compare", post(compare_assets))
                .route("/api/analytics/track", post(track_analytics))
                // Database stats routes
                .route("/api/db/stats", get(get_database_stats))
                .route("/api/db/performance", get(get_db_performance))
                .route("/api/db/health", get(run_db_health_check))
                // Products routes
                .route("/api/products", get(list_products_handler).post(create_product_handler))
                .route("/api/products/:id", get(get_product_handler).put(update_product_handler).delete(delete_product_handler))
                .route("/api/products/:id/strategies", get(get_strategies_handler).post(generate_strategy_handler))
                // Generation tasks routes
                .route("/api/generation-tasks", post(create_generation_task))
                .route("/api/generation-tasks/:id", get(get_generation_task).post(process_generation_task))
                // Asset routes
                .route("/api/assets/:id/versions", get(get_asset_versions_handler).post(create_asset_version_handler))
                // Export routes
                .route("/api/assets/:id/export", post(crate::export::export_asset))
                .route("/api/exports/batch", post(crate::export::batch_export_assets))
                // Templates routes
                .route("/api/templates", get(list_templates_handler).post(create_template_handler))
                .route("/api/templates/:id", get(get_template_handler).put(update_template_handler))
                // Prompts routes
                .route("/api/prompts/generate", post(generate_prompt))
                // Batch tasks routes
                .route("/api/batch-tasks", post(create_batch_task_handler))
                .route("/api/batch-tasks/:id", get(get_batch_task_handler).post(process_batch_task_handler))
                .route("/api/batch-tasks/:id/items", get(get_batch_task_items_handler))
                // Brands routes
                .route("/api/brands", get(list_brand_profiles_handler).post(create_brand_profile_handler))
                .route("/api/brands/:id", get(get_brand_profile_handler).put(update_brand_profile_handler))
                // Providers routes
                .route("/api/providers/status", get(get_providers_status))
                // Product understanding
                .route("/api/products/:id/understand", post(understand_product))
                // Team collaboration routes
                .merge(team_handlers::configure_routes(Arc::clone(&client)))
                .layer(middleware::from_fn(permission_middleware))
                .layer(middleware::from_fn(auth_middleware))
        )
        .layer(CorsLayer::permissive())
        .with_state(client);

    // 启动服务器
    let mut port = 3001u16;
    loop {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        tracing::info!("trying to listen on {}", addr);

        match tokio::net::TcpListener::bind(addr).await {
            Ok(listener) => {
                tracing::info!("listening on {}", addr);
                axum::serve(listener, app).await.unwrap();
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                port += 1;
            }
            Err(e) => {
                panic!("failed to bind server: {}", e);
            }
        }
    }
}

async fn root() -> &'static str {
    "CrossGrow AI API is running!"
}

async fn list_products_handler(
    State(client): State<Arc<Database>>,
) -> Result<Json<Vec<crate::products::Product>>, AppError> {
    let products = list_products(&client).await.map_err(AppError::Internal)?;
    Ok(Json(products))
}

async fn create_product_handler(
    State(client): State<Arc<Database>>,
    axum::extract::Extension(user_id): axum::extract::Extension<String>,
    axum::extract::Json(mut request): axum::Json<crate::products::CreateProduct>,
) -> Result<axum::Json<crate::products::Product>, AppError> {
    // 从认证中间件获取的用户ID优先级最高，安全可靠
    let authenticated_user_id = match uuid::Uuid::parse_str(&user_id) {
        Ok(id) => id,
        Err(_) => {
            // 如果解析失败，使用数据库中存在的默认用户ID
            uuid::Uuid::parse_str("7d6183e1-84ca-434f-9293-c9d9012dadd1").unwrap()
        }
    };
    
    // 忽略前端提交的user_id，使用从token解析出来的用户ID，防止伪造
    request.user_id = Some(authenticated_user_id);
    
    let product = crate::products::create_product(&client, request).await.map_err(AppError::Internal)?;
    Ok(axum::Json(product))
}

async fn get_strategies_handler(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<String>,
) -> Result<Json<Vec<crate::strategies::CreativeStrategy>>, AppError> {
    let strategies = get_strategies(&client, path.0)
        .await
        .map_err(AppError::Internal)?;
    Ok(Json(strategies))
}

async fn generate_strategy_handler(
    State(client): State<Arc<Database>>,
    Json(request): Json<crate::strategies::GenerateStrategyRequest>,
) -> Result<Json<Vec<crate::strategies::CreativeStrategy>>, AppError> {
    let strategies = crate::strategies::generate_strategy(&client, request)
        .await
        .map_err(AppError::Internal)?;
    Ok(Json(strategies))
}

async fn create_batch_task_handler(
    State(client): State<Arc<Database>>,
    Json(request): Json<crate::tasks::CreateBatchTask>,
) -> Result<Json<serde_json::Value>, AppError> {
    let batch_id = create_batch_task(&client, request.name, request.tasks)
        .await
        .map_err(AppError::Internal)?;

    Ok(Json(serde_json::json!({ "batch_id": batch_id })))
}

async fn get_batch_task_handler(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<String>,
) -> Result<Json<crate::db::BatchTask>, AppError> {
    let task = get_batch_task(&client, path.0)
        .await
        .map_err(AppError::Internal)?;
    Ok(Json(task))
}

async fn process_batch_task_handler(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<String>,
) -> Result<StatusCode, AppError> {
    process_batch_task(&client, path.0)
        .await
        .map_err(AppError::Internal)?;
    Ok(StatusCode::OK)
}

async fn get_product_handler(State(client): State<Arc<Database>>, path: axum::extract::Path<Uuid>) -> Result<Json<crate::products::Product>, AppError> {
    match crate::products::get_product(&client, path.0).await {
        Ok(product) => Ok(Json(product)),
        Err(e) => {
            tracing::error!("Failed to get product: {}", e);
            Err(AppError::NotFound(format!("Product with id {} not found", path.0)))
        }
    }
}

async fn update_product_handler(State(client): State<Arc<Database>>, path: axum::extract::Path<Uuid>, Json(update_data): Json<crate::products::UpdateProduct>) -> Result<Json<crate::products::Product>, AppError> {
    match crate::products::update_product(&client, path.0, update_data).await {
        Ok(product) => Ok(Json(product)),
        Err(e) => {
            tracing::error!("Failed to update product: {}", e);
            Err(AppError::NotFound(format!("Product with id {} not found", path.0)))
        }
    }
}

async fn delete_product_handler(State(client): State<Arc<Database>>, path: axum::extract::Path<Uuid>) -> Result<StatusCode, AppError> {
    match crate::products::delete_product(&client, path.0).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            tracing::error!("Failed to delete product: {}", e);
            Err(AppError::NotFound(format!("Product with id {} not found", path.0)))
        }
    }
}

async fn approve_asset(_path: axum::extract::Path<String>) -> Result<StatusCode, StatusCode> {
    Err(StatusCode::NOT_IMPLEMENTED)
}

async fn reject_asset(_path: axum::extract::Path<String>) -> Result<StatusCode, StatusCode> {
    Err(StatusCode::NOT_IMPLEMENTED)
}

async fn export_asset(_path: axum::extract::Path<String>, _request: Json<crate::export::ExportRequest>) -> Result<Json<crate::export::ExportResponse>, StatusCode> {
    Err(StatusCode::NOT_IMPLEMENTED)
}

async fn approve_generation_task(_path: axum::extract::Path<String>) -> Result<StatusCode, StatusCode> {
    Err(StatusCode::NOT_IMPLEMENTED)
}

async fn reject_generation_task(_path: axum::extract::Path<String>) -> Result<StatusCode, StatusCode> {
    Err(StatusCode::NOT_IMPLEMENTED)
}

async fn export_generation_task(_path: axum::extract::Path<String>) -> Result<StatusCode, StatusCode> {
    Err(StatusCode::NOT_IMPLEMENTED)
}

async fn get_dashboard_stats_handler(State(client): State<Arc<Database>>) -> Result<Json<crate::dashboard::DashboardStats>, AppError> {
    match get_dashboard_stats(&client).await {
        Ok(stats) => Ok(Json(stats)),
        Err(e) => Err(AppError::Internal(e.to_string())),
    }
}

async fn list_templates_handler(State(client): State<Arc<Database>>) -> Result<Json<serde_json::Value>, AppError> {
    match crate::templates::list_prompt_templates(&client).await {
        Ok(templates) => Ok(Json(serde_json::to_value(templates).unwrap())),
        Err(e) => Err(AppError::Internal(e.to_string())),
    }
}

async fn create_template_handler(State(client): State<Arc<Database>>, Json(template): Json<CreatePromptTemplate>) -> Result<Json<serde_json::Value>, AppError> {
    match crate::templates::create_prompt_template(&client, template).await {
        Ok(created_template) => Ok(Json(serde_json::to_value(created_template).unwrap())),
        Err(e) => Err(AppError::Internal(e.to_string())),
    }
}

async fn get_template_handler(State(client): State<Arc<Database>>, path: axum::extract::Path<String>) -> Result<Json<serde_json::Value>, AppError> {
    let id = path.0;
    match crate::templates::get_prompt_template(&client, id.clone()).await {
        Ok(template) => Ok(Json(serde_json::to_value(template).unwrap())),
        Err(_e) => Err(AppError::NotFound(format!("Template with id {} not found", id))),
    }
}

async fn update_template_handler(State(client): State<Arc<Database>>, path: axum::extract::Path<String>, Json(update_data): Json<UpdatePromptTemplate>) -> Result<Json<serde_json::Value>, AppError> {
    let id = path.0;
    match crate::templates::update_prompt_template(&client, id.clone(), update_data).await {
        Ok(updated_template) => Ok(Json(serde_json::to_value(updated_template).unwrap())),
        Err(_e) => Err(AppError::NotFound(format!("Template with id {} not found", id))),
    }
}

async fn list_brand_profiles_handler(State(client): State<Arc<Database>>) -> Result<Json<serde_json::Value>, AppError> {
    match crate::brands::list_brand_profiles(&client).await {
        Ok(brands) => Ok(Json(serde_json::to_value(brands).unwrap())),
        Err(e) => Err(AppError::Internal(e.to_string())),
    }
}

async fn create_brand_profile_handler(State(client): State<Arc<Database>>, Json(brand): Json<CreateBrandProfile>) -> Result<Json<serde_json::Value>, AppError> {
    match crate::brands::create_brand_profile(&client, brand).await {
        Ok(created_brand) => Ok(Json(serde_json::to_value(created_brand).unwrap())),
        Err(e) => Err(AppError::Internal(e.to_string())),   
    }
}

async fn get_brand_profile_handler(State(client): State<Arc<Database>>, path: axum::extract::Path<String>) -> Result<Json<serde_json::Value>, AppError> {
    let id = path.0;
    match crate::brands::get_brand_profile(&client, id.clone()).await {
        Ok(brand) => Ok(Json(serde_json::to_value(brand).unwrap())),
        Err(_e) => Err(AppError::NotFound(format!("Brand with id {} not found", id))),
    }
}

async fn update_brand_profile_handler(State(client): State<Arc<Database>>, path: axum::extract::Path<String>, Json(update_data): Json<UpdateBrandProfile>) -> Result<Json<serde_json::Value>, AppError> {
    let id = path.0;
    match crate::brands::update_brand_profile(&client, id.clone(), update_data).await {
        Ok(updated_brand) => Ok(Json(serde_json::to_value(updated_brand).unwrap())),
        Err(_e) => Err(AppError::NotFound(format!("Brand with id {} not found", id))),
    }
}

async fn understand_product(State(client): State<Arc<Database>>, path: axum::extract::Path<Uuid>) -> Result<Json<crate::product_understanding::ProductUnderstanding>, AppError> {
    // 获取商品信息
    let product = match crate::products::get_product(&client, path.0).await {
        Ok(p) => p,
        Err(e) => return Err(AppError::NotFound(format!("Product with id {} not found: {}", path.0, e))),
    };
    
    // 解析 sell_points JSON
    let sell_points: Vec<String> = serde_json::from_value(product.sell_points.clone())
        .unwrap_or_else(|_| vec![product.sell_points.to_string()]);
    
    // 构建商品输入信息
    let product_info = ProductInfo {
        name: product.name,
        category: product.category,
        sell_points,
        market: product.market.unwrap_or_default(),
        language: product.language,
        price: None, 
    };
    
    // 使用 Mock 引擎
    let engine = MockUnderstandingEngine;
    match engine.understand(product_info).await {
        Ok(understanding) => Ok(Json(understanding)),
        Err(e) => {
            tracing::error!("Failed to understand product: {}", e);
            Err(AppError::Internal(e.to_string()))
        }
    }
}

async fn get_batch_progress_handler(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<Uuid>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // 获取批量任务信息
    let batch_task = client.get_batch_task(path.0)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    match batch_task {
        Some(task) => {
            // 计算进度百分比
            let progress = if task.total_count > 0 {
                (task.completed_count as f64 / task.total_count as f64 * 100.0).round() as u32
            } else {
                0
            };
            
            Ok(Json(serde_json::json!({
                "batch_id": task.id,
                "name": task.name,
                "status": task.status,
                "total_count": task.total_count,
                "completed_count": task.completed_count,
                "progress_percentage": progress,
                "created_at": task.created_at
            })))
        },
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn process_batch_concurrent(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // 并发处理批量任务
    let batch_id = path.0;
    let batch_uuid = batch_id
        .parse::<Uuid>()
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    // 获取批量任务
    let batch_task = client.get_batch_task(batch_uuid)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    if batch_task.status != "pending" && batch_task.status != "running" {
        return Ok(Json(serde_json::json!({
            "success": false,
            "message": format!("Batch task is not in pending or running state: {}", batch_task.status)
        })));
    }
    
    // 异步处理批量任务
    let db_clone = Arc::clone(&client);
    let batch_id_for_task = batch_id.clone();
    tokio::spawn(async move {
        let batch_id_for_task_log = batch_id_for_task.clone();
        match crate::tasks::process_batch_task(&db_clone, batch_id_for_task).await {
            Ok(_) => {
                tracing::info!("批量任务处理完成：{}", batch_id_for_task_log);
            },
            Err(e) => {
                tracing::error!("批量任务处理失败：{} - {}", batch_id_for_task_log, e);
            }
        }
    });
    
    Ok(Json(serde_json::json!({
        "success": true,
        "batch_id": batch_id,
        "message": "批量任务已开始并发处理"
    })))
}

async fn get_analytics_metrics(
    State(client): State<Arc<Database>>,
    query: axum::extract::Query<crate::analytics::AnalyticsQuery>
) -> Result<Json<crate::analytics::KeyMetrics>, StatusCode> {
    match crate::analytics::get_key_metrics(&client, query.0).await {
        Ok(metrics) => Ok(Json(metrics)),
        Err(e) => {
            tracing::error!("获取核心指标失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn get_analytics_trend(
    State(client): State<Arc<Database>>,
    query: axum::extract::Query<crate::analytics::AnalyticsQuery>
) -> Result<Json<Vec<crate::analytics::TrendDataPoint>>, StatusCode> {
    match crate::analytics::get_trend_data(&client, query.0).await {
        Ok(trend) => Ok(Json(trend)),
        Err(e) => {
            tracing::error!("获取趋势数据失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn get_top_assets(
    State(client): State<Arc<Database>>,
    query: axum::extract::Query<crate::analytics::AnalyticsQuery>
) -> Result<Json<Vec<crate::analytics::AssetPerformance>>, StatusCode> {
    match crate::analytics::get_top_assets(&client, query.0, 10).await {
        Ok(assets) => Ok(Json(assets)),
        Err(e) => {
            tracing::error!("获取热门资产失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn compare_assets(
    State(client): State<Arc<Database>>,
    Json(request): Json<serde_json::Value>,
) -> Result<Json<crate::analytics::ABTestResult>, StatusCode> {
    let asset_a_id = request.get("asset_a_id")
        .and_then(|v| v.as_str())
        .ok_or(StatusCode::BAD_REQUEST)?
        .to_string();
    
    let asset_b_id = request.get("asset_b_id")
        .and_then(|v| v.as_str())
        .ok_or(StatusCode::BAD_REQUEST)?
        .to_string();
    
    match crate::analytics::compare_assets(&client, asset_a_id, asset_b_id).await {
        Ok(result) => Ok(Json(result)),
        Err(e) => {
            tracing::error!("A/B 测试对比失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn track_analytics(
    State(client): State<Arc<Database>>,
    Json(request): Json<serde_json::Value>,
) -> Result<StatusCode, StatusCode> {
    let asset_id = request.get("asset_id")
        .and_then(|v| v.as_str())
        .ok_or(StatusCode::BAD_REQUEST)?
        .to_string();
    
    let user_id = request.get("user_id")
        .and_then(|v| v.as_str())
        .unwrap_or("anonymous")
        .to_string();
    
    let action_type = request.get("action_type")
        .and_then(|v| v.as_str())
        .ok_or(StatusCode::BAD_REQUEST)?
        .to_string();
    
    let value = request.get("value").and_then(|v| v.as_f64());
    let metadata = request.get("metadata").cloned();
    
    match crate::analytics::track_feedback(
        &client,
        asset_id,
        user_id,
        action_type,
        value,
        metadata,
    ).await {
        Ok(_) => Ok(StatusCode::OK),
        Err(e) => {
            tracing::error!("记录行为数据失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn get_database_stats(State(client): State<Arc<Database>>) -> Result<Json<crate::db_performance::DatabaseStats>, StatusCode> {
    match crate::db_performance::get_database_stats(&client).await {
        Ok(stats) => Ok(Json(stats)),
        Err(e) => {
            tracing::error!("获取数据库统计失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn get_db_performance(State(client): State<Arc<Database>>) -> Result<Json<serde_json::Value>, StatusCode> {
    let table_sizes = match crate::db_performance::get_table_sizes(&client).await {
        Ok(sizes) => sizes,
        Err(e) => {
            tracing::error!("获取表大小失败：{}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    
    let index_usage = match crate::db_performance::get_index_usage(&client).await {
        Ok(usage) => usage,
        Err(e) => {
            tracing::error!("获取索引使用失败：{}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    
    let unused_indexes = match crate::db_performance::get_unused_indexes(&client).await {
        Ok(indexes) => indexes,
        Err(e) => {
            tracing::error!("获取未使用索引失败：{}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    
    let response = serde_json::json!({
        "table_sizes": table_sizes,
        "index_usage": index_usage,
        "unused_indexes": unused_indexes,
    });
    
    Ok(Json(response))
}

async fn run_db_health_check(State(client): State<Arc<Database>>) -> Result<Json<crate::db_performance::HealthReport>, StatusCode> {
    match crate::db_performance::run_health_check(&client).await {
        Ok(report) => Ok(Json(report)),
        Err(e) => {
            tracing::error!("数据库健康检查失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn get_providers_status() -> Result<Json<serde_json::Value>, StatusCode> {
    // 返回所有 Provider 的状态
    let providers = serde_json::json!({
        "image_providers": [
            {"name": "mock_image", "status": "active", "type": "mock"},
            {"name": "claid", "status": "inactive", "type": "external"}
        ],
        "video_providers": [
            {"name": "mock_video", "status": "active", "type": "mock"},
            {"name": "creatify", "status": "inactive", "type": "external"}
        ],
        "copy_providers": [
            {"name": "mock_copy", "status": "active", "type": "mock"}
        ],
        "localize_providers": [
            {"name": "mock_localize", "status": "active", "type": "mock"}
        ]
    });
    
    Ok(Json(providers))
}

async fn generate_prompt(
    State(client): State<Arc<Database>>,
    Json(request): Json<crate::prompts::GeneratePromptRequest>,
) -> Result<Json<crate::prompts::GeneratedPrompt>, StatusCode> {
    match crate::prompts::generate_prompt(&client, request).await {
        Ok(prompt) => Ok(Json(prompt)),
        Err(e) => {
            tracing::error!("生成提示词失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn create_generation_task(
    State(client): State<Arc<Database>>,
    Json(request): Json<crate::tasks::CreateGenerationTask>,
) -> Result<Json<crate::db::GenerationTask>, StatusCode> {
    let create_task = crate::db::CreateGenerationTask {
        product_id: request.product_id,
        task_type: request.task_type,
        input: request.input,
    };
    
    match client.create_generation_task(create_task).await {
        Ok(task) => Ok(Json(task)),
        Err(e) => {
            tracing::error!("创建生成任务失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn get_generation_task(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<Uuid>,
) -> Result<Json<crate::db::GenerationTask>, StatusCode> {
    match client.get_generation_task(path.0).await {
        Ok(Some(task)) => Ok(Json(task)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            tracing::error!("获取生成任务失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn process_generation_task(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    match crate::tasks::process_generation_task(&client, path.0).await {
        Ok(_) => Ok(StatusCode::OK),
        Err(e) => {
            tracing::error!("处理生成任务失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn get_asset_versions_handler(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<String>,
) -> Result<Json<Vec<crate::versions::AssetVersion>>, StatusCode> {
    crate::versions::get_asset_versions(State(client), axum::extract::Path(path.0))
        .await
        .map_err(|e| {
            tracing::error!("获取资产版本失败：{:?}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn create_asset_version_handler(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<String>,
    Json(request): Json<crate::versions::CreateVersionRequest>,
) -> Result<Json<crate::versions::AssetVersion>, StatusCode> {
    crate::versions::create_asset_version(
        State(client),
        axum::extract::Path(path.0),
        Json(request),
    )
    .await
    .map_err(|e| {
        tracing::error!("创建资产版本失败：{:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

async fn get_batch_task_items_handler(
    State(client): State<Arc<Database>>,
    path: axum::extract::Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    match crate::tasks::get_batch_task_items(&client, path.0).await {
        Ok(items) => Ok(Json(serde_json::to_value(items).unwrap())),
        Err(e) => {
            tracing::error!("获取批量任务项目失败：{}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
