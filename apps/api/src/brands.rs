use crate::db::Database;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct BrandProfile {
    pub id: String,
    pub logo: String,
    pub brand_color: String,
    pub font: String,
    pub tone_of_voice: String,
    pub banned_words: String,
    pub banned_visuals: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct CreateBrandProfile {
    pub logo: String,
    pub brand_color: String,
    pub font: String,
    pub tone_of_voice: String,
    pub banned_words: String,
    pub banned_visuals: String,
}

#[derive(Deserialize)]
pub struct UpdateBrandProfile {
    pub logo: Option<String>,
    pub brand_color: Option<String>,
    pub font: Option<String>,
    pub tone_of_voice: Option<String>,
    pub banned_words: Option<String>,
    pub banned_visuals: Option<String>,
}

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct DbBrandProfile {
    pub id: Uuid,
    pub logo: String,
    pub brand_color: String,
    pub font: String,
    pub tone_of_voice: String,
    pub banned_words: String,
    pub banned_visuals: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn create_brand_profile(db: &Database, brand: CreateBrandProfile) -> Result<BrandProfile, String> {
    let db_brand = crate::db::CreateBrandProfile {
        logo: brand.logo,
        brand_color: brand.brand_color,
        font: brand.font,
        tone_of_voice: brand.tone_of_voice,
        banned_words: brand.banned_words,
        banned_visuals: brand.banned_visuals,
    };
    
    let created = db.create_brand_profile(db_brand)
        .await
        .map_err(|e| e.to_string())?;

    Ok(BrandProfile {
        id: created.id.to_string(),
        logo: created.logo,
        brand_color: created.brand_color,
        font: created.font,
        tone_of_voice: created.tone_of_voice,
        banned_words: created.banned_words,
        banned_visuals: created.banned_visuals,
        created_at: created.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default(),
    })
}

pub async fn get_brand_profile(db: &Database, id: String) -> Result<BrandProfile, String> {
    let id_uuid = Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let brand = db.get_brand_profile(id_uuid)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Brand profile not found".to_string())?;

    Ok(BrandProfile {
        id: brand.id.to_string(),
        logo: brand.logo,
        brand_color: brand.brand_color,
        font: brand.font,
        tone_of_voice: brand.tone_of_voice,
        banned_words: brand.banned_words,
        banned_visuals: brand.banned_visuals,
        created_at: brand.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default(),
    })
}

pub async fn update_brand_profile(db: &Database, id: String, update_data: UpdateBrandProfile) -> Result<BrandProfile, String> {
    let db_update = crate::db::UpdateBrandProfile {
        logo: update_data.logo,
        brand_color: update_data.brand_color,
        font: update_data.font,
        tone_of_voice: update_data.tone_of_voice,
        banned_words: update_data.banned_words,
        banned_visuals: update_data.banned_visuals,
    };
    
    let id_uuid = Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let updated = db.update_brand_profile(id_uuid, db_update)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Brand profile not found".to_string())?;

    Ok(BrandProfile {
        id: updated.id.to_string(),
        logo: updated.logo,
        brand_color: updated.brand_color,
        font: updated.font,
        tone_of_voice: updated.tone_of_voice,
        banned_words: updated.banned_words,
        banned_visuals: updated.banned_visuals,
        created_at: updated.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default(),
    })
}

pub async fn list_brand_profiles(db: &Database) -> Result<Vec<BrandProfile>, String> {
    let brands = db.list_brand_profiles()
        .await
        .map_err(|e| e.to_string())?;

    Ok(brands.into_iter().map(|b| BrandProfile {
        id: b.id.to_string(),
        logo: b.logo,
        brand_color: b.brand_color,
        font: b.font,
        tone_of_voice: b.tone_of_voice,
        banned_words: b.banned_words,
        banned_visuals: b.banned_visuals,
        created_at: b.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default(),
    }).collect())
}