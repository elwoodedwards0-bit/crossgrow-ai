use crate::db::Database;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct DashboardStats {
    pub total_products: i64,
    pub total_tasks: i64,
    pub successful_tasks: i64,
    pub failed_tasks: i64,
}

pub async fn get_dashboard_stats(db: &Database) -> Result<DashboardStats, String> {
    let stats = db.get_dashboard_stats()
        .await
        .map_err(|e| e.to_string())?;

    Ok(DashboardStats {
        total_products: stats.total_products,
        total_tasks: stats.total_tasks,
        successful_tasks: stats.successful_tasks,
        failed_tasks: stats.failed_tasks,
    })
}