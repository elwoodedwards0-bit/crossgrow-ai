use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::{error, info, warn};

/// 应用级错误类型
#[derive(Error, Debug)]
pub enum AppError {
    #[error("数据库错误：{0}")]
    Database(#[from] sqlx::Error),

    #[error("Redis 错误：{0}")]
    Redis(#[from] redis::RedisError),

    #[error("序列化错误：{0}")]
    Serialization(#[from] serde_json::Error),

    #[error("验证错误：{0}")]
    Validation(String),

    #[error("资源不存在：{0}")]
    NotFound(String),

    #[error("未授权：{0}")]
    Unauthorized(String),

    #[error("禁止访问：{0}")]
    Forbidden(String),

    #[error("内部服务器错误：{0}")]
    Internal(String),

    #[error("外部服务错误：{0}")]
    ExternalService(String),

    #[error("重试失败：{message}, 重试次数：{retries}")]
    RetryFailed {
        message: String,
        retries: u32,
    },
}

/// 错误响应结构
#[derive(Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_code, message) = match &self {
            AppError::Database(e) => {
                error!(error = %e, "数据库操作失败");
                (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR", e.to_string())
            }
            AppError::Redis(e) => {
                error!(error = %e, "Redis 操作失败");
                (StatusCode::INTERNAL_SERVER_ERROR, "REDIS_ERROR", e.to_string())
            }
            AppError::Serialization(e) => {
                error!(error = %e, "序列化失败");
                (StatusCode::INTERNAL_SERVER_ERROR, "SERIALIZATION_ERROR", e.to_string())
            }
            AppError::Validation(msg) => {
                warn!("验证失败：{}", msg);
                (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", msg.clone())
            }
            AppError::NotFound(resource) => {
                warn!("资源不存在：{}", resource);
                (StatusCode::NOT_FOUND, "NOT_FOUND", format!("{} 不存在", resource))
            }
            AppError::Unauthorized(reason) => {
                warn!("未授权访问：{}", reason);
                (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", reason.clone())
            }
            AppError::Forbidden(reason) => {
                warn!("禁止访问：{}", reason);
                (StatusCode::FORBIDDEN, "FORBIDDEN", reason.clone())
            }
            AppError::Internal(msg) => {
                error!("内部错误：{}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", msg.clone())
            }
            AppError::ExternalService(service) => {
                error!("外部服务失败：{}", service);
                (StatusCode::BAD_GATEWAY, "EXTERNAL_SERVICE_ERROR", format!("{} 服务失败", service))
            }
            AppError::RetryFailed { message, retries } => {
                error!(message = %message, retries = retries, "重试失败");
                (StatusCode::SERVICE_UNAVAILABLE, "RETRY_FAILED", format!("{} (已重试 {} 次)", message, retries))
            }
        };

        let body = ErrorResponse {
            error: error_code.to_string(),
            message,
            code: error_code.to_string(),
            details: None,
        };

        (status, Json(body)).into_response()
    }
}

/// 结果类型别名
pub type Result<T> = std::result::Result<T, AppError>;

/// 重试配置
#[derive(Debug, Clone)]
pub struct RetryConfig {
    /// 最大重试次数
    pub max_retries: u32,
    /// 初始延迟（秒）
    pub initial_delay_secs: u64,
    /// 最大延迟（秒）
    pub max_delay_secs: u64,
    /// 乘数因子（用于指数退避）
    pub multiplier: f64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_delay_secs: 1,
            max_delay_secs: 60,
            multiplier: 2.0,
        }
    }
}

/// 带重试的执行器
pub async fn execute_with_retry<F, Fut, T>(
    operation: F,
    config: RetryConfig,
) -> Result<T>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let mut retries = 0;
    let mut delay = config.initial_delay_secs;

    loop {
        match operation().await {
            Ok(result) => return Ok(result),
            Err(e) => {
                retries += 1;

                if retries >= config.max_retries {
                    error!(
                        error = %e,
                        retries = retries,
                        "操作失败，已达到最大重试次数"
                    );
                    return Err(AppError::RetryFailed {
                        message: e.to_string(),
                        retries,
                    });
                }

                warn!(
                    error = %e,
                    retry = retries,
                    delay_secs = delay,
                    "操作失败，准备重试"
                );

                // 等待延迟
                tokio::time::sleep(tokio::time::Duration::from_secs(delay)).await;

                // 计算下一次延迟（指数退避）
                delay = ((delay as f64 * config.multiplier) as u64)
                    .min(config.max_delay_secs);
            }
        }
    }
}

/// 告警级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertLevel {
    Info,
    Warning,
    Error,
    Critical,
}

/// 告警通知
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertNotification {
    pub level: AlertLevel,
    pub title: String,
    pub message: String,
    pub source: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl AlertNotification {
    pub fn new(level: AlertLevel, title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            level,
            title: title.into(),
            message: message.into(),
            source: "crossgrow-ai".to_string(),
            timestamp: chrono::Utc::now(),
            metadata: None,
        }
    }

    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

/// 告警发送器 trait
#[async_trait::async_trait]
pub trait AlertSender: Send + Sync {
    async fn send(&self, alert: &AlertNotification) -> Result<()>;
}

/// Webhook 告警发送器
pub struct WebhookAlertSender {
    webhook_url: String,
}

impl WebhookAlertSender {
    pub fn new(webhook_url: String) -> Self {
        Self { webhook_url }
    }

    pub fn from_env(var_name: &str) -> Option<Self> {
        std::env::var(var_name).ok().map(Self::new)
    }
}

#[async_trait::async_trait]
impl AlertSender for WebhookAlertSender {
    async fn send(&self, alert: &AlertNotification) -> Result<()> {
        let client = reqwest::Client::new();

        let payload = serde_json::json!({
            "level": format!("{:?}", alert.level),
            "title": alert.title,
            "message": alert.message,
            "source": alert.source,
            "timestamp": alert.timestamp,
            "metadata": alert.metadata,
        });

        match client
            .post(&self.webhook_url)
            .json(&payload)
            .timeout(std::time::Duration::from_secs(10))
            .send()
            .await
        {
            Ok(response) => {
                if response.status().is_success() {
                    info!(alert_title = %alert.title, "Webhook 告警发送成功");
                    Ok(())
                } else {
                    let status = response.status();
                    error!(status = %status, "Webhook 告警发送失败");
                    Err(AppError::ExternalService(format!("Webhook 返回状态码 {}", status)))
                }
            }
            Err(e) => {
                error!(error = %e, "Webhook 请求失败");
                Err(AppError::ExternalService(format!("Webhook 请求失败：{}", e)))
            }
        }
    }
}

/// 告警管理器
pub struct AlertManager {
    senders: Vec<Box<dyn AlertSender>>,
}

impl AlertManager {
    pub fn new() -> Self {
        Self {
            senders: Vec::new(),
        }
    }

    pub fn add_sender(&mut self, sender: Box<dyn AlertSender>) {
        self.senders.push(sender);
    }

    pub async fn send_alert(&self, alert: AlertNotification) {
        let _level = alert.level;
        let title = alert.title.clone();

        for sender in &self.senders {
            match sender.send(&alert).await {
                Ok(_) => info!("告警发送成功：{}", title),
                Err(e) => error!(error = %e, "告警发送失败：{}", title),
            }
        }
    }

    /// 快速发送错误告警
    pub async fn send_error(&self, title: impl Into<String>, message: impl Into<String>) {
        let alert = AlertNotification::new(AlertLevel::Error, title, message);
        self.send_alert(alert).await;
    }

    /// 快速发送警告告警
    pub async fn send_warning(&self, title: impl Into<String>, message: impl Into<String>) {
        let alert = AlertNotification::new(AlertLevel::Warning, title, message);
        self.send_alert(alert).await;
    }

    /// 快速发送严重告警
    pub async fn send_critical(&self, title: impl Into<String>, message: impl Into<String>) {
        let alert = AlertNotification::new(AlertLevel::Critical, title, message);
        self.send_alert(alert).await;
    }
}

impl Default for AlertManager {
    fn default() -> Self {
        let mut manager = Self::new();

        // 自动从环境变量加载 Webhook
        if let Some(webhook_sender) = WebhookAlertSender::from_env("ALERT_WEBHOOK_URL") {
            manager.add_sender(Box::new(webhook_sender));
        }

        manager
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_retry_success() {
        let attempts = std::sync::Arc::new(tokio::sync::Mutex::new(0));
        let attempts_clone = attempts.clone();
        
        let result = execute_with_retry(
            move || {
                let attempts = attempts_clone.clone();
                async move {
                    let mut count = attempts.lock().await;
                    *count += 1;
                    if *count < 2 {
                        Err(AppError::Internal("临时错误".to_string()))
                    } else {
                        Ok("success".to_string())
                    }
                }
            },
            RetryConfig::default(),
        )
        .await;

        assert!(result.is_ok());
        assert_eq!(*attempts.lock().await, 2);
    }

    #[tokio::test]
    async fn test_retry_failed() {
        let result = execute_with_retry(
            || async { Err::<String, _>(AppError::Internal("持续错误".to_string())) },
            RetryConfig {
                max_retries: 2,
                ..Default::default()
            },
        )
        .await;

        assert!(result.is_err());
        match result.unwrap_err() {
            AppError::RetryFailed { retries, .. } => assert_eq!(retries, 2),
            _ => panic!("Expected RetryFailed error"),
        }
    }
}
