use crate::db::Database;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct PromptTemplate {
    pub id: String,
    pub name: String,
    pub content: String,
    pub platform: Option<String>,
    pub locale: Option<String>,
    pub status: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
pub struct CreatePromptTemplate {
    pub name: String,
    pub content: String,
    pub platform: String,
    pub locale: String,
    pub status: String,
}

#[derive(Deserialize)]
pub struct UpdatePromptTemplate {
    pub name: Option<String>,
    pub content: Option<String>,
    pub platform: Option<String>,
    pub locale: Option<String>,
    pub status: Option<String>,
}

pub async fn create_prompt_template(db: &Database, template: CreatePromptTemplate) -> Result<PromptTemplate, String> {
    let db_template = crate::db::CreatePromptTemplate {
        name: template.name,
        content: template.content,
        platform: Some(template.platform),
        locale: Some(template.locale),
        status: template.status,
    };
    
    let created = db.create_prompt_template(db_template)
        .await
        .map_err(|e| e.to_string())?;

    Ok(PromptTemplate {
        id: created.id.to_string(),
        name: created.name,
        content: created.content,
        platform: created.platform,
        locale: created.locale,
        status: created.status,
        created_at: created.created_at,
    })
}

pub async fn get_prompt_template(db: &Database, id: String) -> Result<PromptTemplate, String> {
    let id_uuid = Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let template = db.get_prompt_template(id_uuid)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Template not found".to_string())?;

    Ok(PromptTemplate {
        id: template.id.to_string(),
        name: template.name,
        content: template.content,
        platform: template.platform,
        locale: template.locale,
        status: template.status,
        created_at: template.created_at,
    })
}

pub async fn update_prompt_template(db: &Database, id: String, update_data: UpdatePromptTemplate) -> Result<PromptTemplate, String> {
    let db_update = crate::db::UpdatePromptTemplate {
        name: update_data.name,
        content: update_data.content,
        platform: update_data.platform,
        locale: update_data.locale,
        status: update_data.status,
    };
    
    let id_uuid = Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let updated = db.update_prompt_template(id_uuid, db_update)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Template not found".to_string())?;

    Ok(PromptTemplate {
        id: updated.id.to_string(),
        name: updated.name,
        content: updated.content,
        platform: updated.platform,
        locale: updated.locale,
        status: updated.status,
        created_at: updated.created_at,
    })
}

pub async fn list_prompt_templates(db: &Database) -> Result<Vec<PromptTemplate>, String> {
    let templates = db.list_prompt_templates()
        .await
        .map_err(|e| e.to_string())?;

    Ok(templates.into_iter().map(|t| PromptTemplate {
        id: t.id.to_string(),
        name: t.name,
        content: t.content,
        platform: t.platform,
        locale: t.locale,
        status: t.status,
        created_at: t.created_at,
    }).collect())
}