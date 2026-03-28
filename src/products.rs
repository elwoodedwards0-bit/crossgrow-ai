use crate::db::{Database, CreateProduct as DbCreateProduct, UpdateProduct as DbUpdateProduct};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct Product {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub name: String,
    pub category: String,
    pub sell_points: serde_json::Value,
    pub market: Option<String>,
    pub language: String,
    pub images: serde_json::Value,
    pub link: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
pub struct CreateProduct {
    pub user_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub name: String,
    pub category: String,
    pub sell_points: serde_json::Value,
    pub market: Option<String>,
    pub language: String,
    pub images: serde_json::Value,
    pub link: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateProduct {
    pub user_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub name: Option<String>,
    pub category: Option<String>,
    pub sell_points: Option<serde_json::Value>,
    pub market: Option<String>,
    pub language: Option<String>,
    pub images: Option<serde_json::Value>,
    pub link: Option<String>,
}

pub async fn create_product(db: &Database, product: CreateProduct) -> Result<Product, String> {
    let db_product = DbCreateProduct {
        user_id: product.user_id,
        name: product.name,
        category: product.category,
        sell_points: product.sell_points,
        market: product.market,
        language: product.language,
        images: product.images,
        link: product.link,
        brand_id: product.brand_id,
    };
    
    let created = db.create_product(db_product)
        .await
        .map_err(|e| e.to_string())?;

    Ok(Product {
        id: created.id,
        user_id: created.user_id,
        name: created.name,
        category: created.category,
        sell_points: created.sell_points,
        market: created.market,
        language: created.language,
        images: created.images,
        link: created.link,
        brand_id: created.brand_id,
        created_at: created.created_at,
        updated_at: created.updated_at,
    })
}

pub async fn get_product(db: &Database, id: Uuid) -> Result<Product, String> {
    let product = db.get_product(id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Product not found".to_string())?;

    Ok(Product {
        id: product.id,
        user_id: product.user_id,
        name: product.name,
        category: product.category,
        sell_points: product.sell_points,
        market: product.market,
        language: product.language,
        images: product.images,
        link: product.link,
        brand_id: product.brand_id,
        created_at: product.created_at,
        updated_at: product.updated_at,
    })
}

pub async fn update_product(db: &Database, id: Uuid, update_data: UpdateProduct) -> Result<Product, String> {
    let db_update = DbUpdateProduct {
        user_id: update_data.user_id,
        name: update_data.name,
        category: update_data.category,
        sell_points: update_data.sell_points,
        market: update_data.market,
        language: update_data.language,
        images: update_data.images,
        link: update_data.link,
        brand_id: update_data.brand_id,
    };
    
    let updated = db.update_product(id, db_update)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Product not found".to_string())?;

    Ok(Product {
        id: updated.id,
        user_id: updated.user_id,
        name: updated.name,
        category: updated.category,
        sell_points: updated.sell_points,
        market: updated.market,
        language: updated.language,
        images: updated.images,
        link: updated.link,
        brand_id: updated.brand_id,
        created_at: updated.created_at,
        updated_at: updated.updated_at,
    })
}

pub async fn delete_product(db: &Database, id: Uuid) -> Result<(), String> {
    db.delete_product(id)
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}

pub async fn list_products(db: &Database) -> Result<Vec<Product>, String> {
    let products = db.list_products()
        .await
        .map_err(|e| e.to_string())?;

    Ok(products.into_iter().map(|p| Product {
        id: p.id,
        user_id: p.user_id,
        name: p.name,
        category: p.category,
        sell_points: p.sell_points,
        market: p.market,
        language: p.language,
        images: p.images,
        link: p.link,
        brand_id: p.brand_id,
        created_at: p.created_at,
        updated_at: p.updated_at,
    }).collect())
}