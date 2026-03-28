use sqlx::PgPool;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub category: String,
    pub sell_points: String,
    pub market: String,
    pub language: String,
    pub images: String,
    pub link: Option<String>,
    pub brand_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreateProduct {
    pub name: String,
    pub category: String,
    pub sell_points: String,
    pub market: String,
    pub language: String,
    pub images: String,
    pub link: Option<String>,
    pub brand_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct UpdateProduct {
    pub name: Option<String>,
    pub category: Option<String>,
    pub sell_points: Option<String>,
    pub market: Option<String>,
    pub language: Option<String>,
    pub images: Option<String>,
    pub link: Option<String>,
    pub brand_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct GenerationTask {
    pub id: String,
    pub product_id: String,
    pub task_type: String,
    pub status: String,
    pub input: String,
    pub output: Option<String>,
    pub error_message: Option<String>,
    pub retry_count: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BatchTask {
    pub id: String,
    pub name: String,
    pub status: String,
    pub total_tasks: i32,
    pub completed_tasks: i32,
    pub failed_tasks: i32,
    pub error_message: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BatchTaskItem {
    pub id: String,
    pub batch_id: String,
    pub task_id: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct AuditHistory {
    pub id: String,
    pub task_id: Option<String>,
    pub asset_id: Option<String>,
    pub action: String,
    pub reviewer_id: String,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreateGenerationTask {
    pub product_id: String,
    pub task_type: String,
    pub input: String,
}

#[derive(Serialize, Deserialize)]
pub struct ProductUnderstanding {
    pub category: String,
    pub sub_category: String,
    pub audience: String,
    pub use_scene: String,
    pub price_level: String,
    pub visual_style: String,
    pub platform_priority: String,
    pub risk_notes: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreativeStrategy {
    pub id: String,
    pub product_id: String,
    pub hook: String,
    pub core_message: String,
    pub scene_plan: String,
    pub shot_plan: String,
    pub emotion_tone: String,
    pub cta: String,
    pub score: i32,
    pub platform: String,
    pub locale: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct GenerateStrategyRequest {
    pub product_id: String,
}

#[derive(Serialize, Deserialize)]
pub struct PromptTemplate {
    pub id: String,
    pub name: String,
    pub content: String,
    pub platform: Option<String>,
    pub locale: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreatePromptTemplate {
    pub name: String,
    pub content: String,
    pub platform: Option<String>,
    pub locale: Option<String>,
    pub status: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct UpdatePromptTemplate {
    pub name: Option<String>,
    pub content: Option<String>,
    pub platform: Option<String>,
    pub locale: Option<String>,
    pub status: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct BrandProfile {
    pub id: String,
    pub user_id: String,
    pub logo: Option<String>,
    pub brand_color: Option<String>,
    pub font: Option<String>,
    pub tone_of_voice: Option<String>,
    pub banned_words: String,
    pub banned_visuals: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreateBrandProfile {
    pub user_id: String,
    pub logo: Option<String>,
    pub brand_color: Option<String>,
    pub font: Option<String>,
    pub tone_of_voice: Option<String>,
    pub banned_words: String,
    pub banned_visuals: String,
}

#[derive(Serialize, Deserialize)]
pub struct UpdateBrandProfile {
    pub logo: Option<String>,
    pub brand_color: Option<String>,
    pub font: Option<String>,
    pub tone_of_voice: Option<String>,
    pub banned_words: Option<String>,
    pub banned_visuals: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct DashboardStats {
    pub total_products: i64,
    pub total_tasks: i64,
    pub successful_tasks: i64,
    pub failed_tasks: i64,
}

pub struct Database {
    pub pool: PgPool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPool::connect(database_url).await?;
        Ok(Self { pool })
    }

    // Product operations
    pub async fn create_product(&self, product: CreateProduct) -> Result<Product, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        
        let result = sqlx::query!(
            r#"INSERT INTO products (id, name, category, sell_points, market, language, images, link, brand_id, created_at, updated_at) 
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)"#,
            id,
            product.name,
            product.category,
            product.sell_points,
            product.market,
            product.language,
            product.images,
            product.link,
            product.brand_id,
            now
        ).execute(&self.pool).await?;
        
        Ok(Product {
            id,
            name: product.name,
            category: product.category,
            sell_points: product.sell_points,
            market: product.market,
            language: product.language,
            images: product.images,
            link: product.link,
            brand_id: product.brand_id,
            created_at: now.to_string(),
            updated_at: now.to_string(),
        })
    }

    pub async fn get_product(&self, id: String) -> Result<Option<Product>, sqlx::Error> {
        let result = sqlx::query_as!(
            Product,
            r#"SELECT id, name, category, sell_points, market, language, images, link, brand_id, created_at, updated_at 
               FROM products WHERE id = $1"#,
            id
        ).fetch_optional(&self.pool).await?;
        
        Ok(result)
    }

    pub async fn update_product(&self, id: String, update_data: UpdateProduct) -> Result<Option<Product>, sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        let result = sqlx::query_as!(
            Product,
            r#"UPDATE products SET 
                name = COALESCE($2, name), 
                category = COALESCE($3, category), 
                sell_points = COALESCE($4, sell_points), 
                market = COALESCE($5, market), 
                language = COALESCE($6, language), 
                images = COALESCE($7, images), 
                link = COALESCE($8, link), 
                brand_id = COALESCE($9, brand_id), 
                updated_at = $10 
               WHERE id = $1 
               RETURNING id, name, category, sell_points, market, language, images, link, brand_id, created_at, updated_at"#,
            id,
            update_data.name,
            update_data.category,
            update_data.sell_points,
            update_data.market,
            update_data.language,
            update_data.images,
            update_data.link,
            update_data.brand_id,
            now
        ).fetch_optional(&self.pool).await?;
        
        Ok(result)
    }

    pub async fn delete_product(&self, id: String) -> Result<bool, sqlx::Error> {
        let result = sqlx::query!(
            "DELETE FROM products WHERE id = $1",
            id
        ).execute(&self.pool).await?;
        
        Ok(result.rows_affected() > 0)
    }

    pub async fn list_products(&self) -> Result<Vec<Product>, sqlx::Error> {
        let result = sqlx::query_as!(
            Product,
            r#"SELECT id, name, category, sell_points, market, language, images, link, brand_id, created_at, updated_at 
               FROM products ORDER BY created_at DESC"#
        ).fetch_all(&self.pool).await?;
        
        Ok(result)
    }

    // Generation Task operations
    pub async fn create_generation_task(&self, task: CreateGenerationTask) -> Result<GenerationTask, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        
        let result = sqlx::query!(
            r#"INSERT INTO generation_tasks (id, product_id, type, status, input, output, error_message, retry_count, created_at) 
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
            id,
            task.product_id,
            task.task_type,
            "pending",
            task.input,
            None::<String>,
            None::<String>,
            0,
            now
        ).execute(&self.pool).await?;
        
        Ok(GenerationTask {
            id,
            product_id: task.product_id,
            task_type: task.task_type,
            status: "pending".to_string(),
            input: task.input,
            output: None,
            error_message: None,
            retry_count: 0,
            created_at: now.to_string(),
            updated_at: now.to_string(),
        })
    }

    pub async fn get_generation_task(&self, id: String) -> Result<Option<GenerationTask>, sqlx::Error> {
        let result = sqlx::query_as!(
            GenerationTask,
            r#"SELECT id, product_id, type as task_type, status, input, output, error_message, retry_count, created_at, updated_at 
               FROM generation_tasks WHERE id = $1"#,
            id
        ).fetch_optional(&self.pool).await?;
        
        Ok(result)
    }

    pub async fn update_generation_task_status(&self, id: String, status: String, output: Option<String>, error_message: Option<String>) -> Result<Option<GenerationTask>, sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        let result = sqlx::query_as!(
            GenerationTask,
            r#"UPDATE generation_tasks SET 
                status = $2, 
                output = COALESCE($3, output), 
                error_message = COALESCE($4, error_message), 
                updated_at = $5 
               WHERE id = $1 
               RETURNING id, product_id, type as task_type, status, input, output, error_message, retry_count, created_at, updated_at"#,
            id,
            status,
            output,
            error_message,
            now
        ).fetch_optional(&self.pool).await?;
        
        Ok(result)
    }

    pub async fn list_generation_tasks(&self) -> Result<Vec<GenerationTask>, sqlx::Error> {
        let result = sqlx::query_as!(
            GenerationTask,
            r#"SELECT id, product_id, type as task_type, status, input, output, error_message, retry_count, created_at, updated_at 
               FROM generation_tasks ORDER BY created_at DESC"#
        ).fetch_all(&self.pool).await?;
        
        Ok(result)
    }

    // Product Understanding operations
    pub async fn generate_product_understanding(&self, product_id: String) -> Result<ProductUnderstanding, sqlx::Error> {
        let product = self.get_product(product_id.clone()).await?
            .ok_or(sqlx::Error::RowNotFound)?;
        
        // Generate understanding based on product attributes
        let understanding = ProductUnderstanding {
            category: product.category.clone(),
            sub_category: match product.category.as_str() {
                "electronics" => "audio_devices".to_string(),
                "clothing" => "apparel".to_string(),
                _ => "other".to_string(),
            },
            audience: "tech_savvy_consumers".to_string(),
            use_scene: "daily_use".to_string(),
            price_level: if product.sell_points.contains("premium") {
                "high".to_string()
            } else if product.sell_points.contains("budget") {
                "low".to_string()
            } else {
                "medium".to_string()
            },
            visual_style: "modern_clean".to_string(),
            platform_priority: "tiktok_amazon".to_string(),
            risk_notes: "check_compatibility".to_string(),
        };
        
        Ok(understanding)
    }

    // Creative Strategy operations
    pub async fn create_creative_strategy(&self, strategy: &GenerateStrategyRequest) -> Result<CreativeStrategy, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        
        // First get product understanding
        let understanding = self.generate_product_understanding(strategy.product_id.clone()).await?;
        
        // Generate strategy based on understanding
        let hook = format!("{} meets {}", understanding.category, understanding.use_scene);
        let core_message = format!("Experience {} with our {}", understanding.use_scene, understanding.category);
        let scene_plan = serde_json::to_string(&vec![understanding.use_scene.clone()]).unwrap();
        let shot_plan = serde_json::to_string(&vec!["close-up of product".to_string(), "user in scene".to_string()]).unwrap();
        
        let result = sqlx::query!(
            r#"INSERT INTO creative_strategies (id, product_id, user_id, hook, core_message, scene_plan, shot_plan, emotion_tone, cta, score) 
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
            id,
            strategy.product_id,
            "default_user", // TODO: Get from auth context
            hook,
            core_message,
            scene_plan,
            shot_plan,
            understanding.visual_style,
            "Buy now and enjoy",
            85
        ).execute(&self.pool).await?;
        
        Ok(CreativeStrategy {
            id,
            product_id: strategy.product_id,
            hook,
            core_message,
            scene_plan,
            shot_plan,
            emotion_tone: understanding.visual_style,
            cta: "Buy now and enjoy".to_string(),
            score: 85,
            platform: "general".to_string(),
            locale: "en".to_string(),
            status: "active".to_string(),
            created_at: now.to_string(),
            updated_at: now.to_string(),
        })
    }

    /// 生成 3 个不同的创意策略
    pub async fn create_multiple_creative_strategies(&self, request: GenerateStrategyRequest) -> Result<Vec<CreativeStrategy>, sqlx::Error> {
        // 获取产品理解
        let understanding = self.generate_product_understanding(request.product_id.clone()).await?;
        
        // 生成 3 个不同的策略方向
        let strategies_data = vec![
            // 策略 1: 问题解决方案
            (
                format!("Tired of {}? Try this!", understanding.use_scene),
                format!("The ultimate solution for {}", understanding.category),
                vec!["problem_scene".to_string(), "solution_demo".to_string()],
                vec!["frustrated_user".to_string(), "product_saves_day".to_string()],
                "relatable_energetic".to_string(),
                "Shop now and transform your life".to_string(),
            ),
            // 策略 2: 生活方式展示
            (
                format!("Elevate your {} experience", understanding.category),
                format!("Experience {} like never before", understanding.use_scene),
                vec!["lifestyle_scene".to_string(), "aspirational_moment".to_string()],
                vec!["aesthetic_product_shot".to_string(), "happy_customer".to_string()],
                understanding.visual_style.clone(),
                "Upgrade today".to_string(),
            ),
            // 策略 3: 对比展示
            (
                "Before vs After - See the Difference".to_string(),
                format!("Why {} matters for your {}", understanding.category, understanding.use_scene),
                vec!["before_scene".to_string(), "after_scene".to_string()],
                vec!["comparison_shot".to_string(), "results_closeup".to_string()],
                "informative_trustworthy".to_string(),
                "Get yours now".to_string(),
            ),
        ];
        
        let mut strategies = Vec::new();
        
        for (hook, core_message, scene_plan, shot_plan, emotion_tone, cta) in strategies_data {
            let id = uuid::Uuid::new_v4().to_string();
            let now = chrono::Utc::now().naive_utc();
            
            let scene_plan_json = serde_json::to_string(&scene_plan).unwrap();
            let shot_plan_json = serde_json::to_string(&shot_plan).unwrap();
            
            sqlx::query!(
                r#"INSERT INTO creative_strategies (id, product_id, user_id, hook, core_message, scene_plan, shot_plan, emotion_tone, cta, score) 
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
                id,
                request.product_id,
                "default_user", // TODO: Get from auth context
                hook,
                core_message,
                scene_plan_json,
                shot_plan_json,
                emotion_tone,
                cta,
                85
            ).execute(&self.pool).await?;
            
            strategies.push(CreativeStrategy {
                id,
                product_id: request.product_id.clone(),
                hook,
                core_message,
                scene_plan: scene_plan_json,
                shot_plan: shot_plan_json,
                emotion_tone,
                cta,
                score: 85,
                platform: "general".to_string(),
                locale: "en".to_string(),
                status: "active".to_string(),
                created_at: now.to_string(),
                updated_at: now.to_string(),
            });
        }
        
        Ok(strategies)
    }

    pub async fn get_strategies_for_product(&self, product_id: String) -> Result<Vec<CreativeStrategy>, sqlx::Error> {
        let result = sqlx::query_as!(
            CreativeStrategy,
            r#"SELECT id, product_id, hook, core_message, scene_plan, shot_plan, emotion_tone, cta, score, 
                      'general' as platform, 'en' as locale, 'active' as status, created_at, updated_at 
               FROM creative_strategies WHERE product_id = $1 ORDER BY created_at DESC"#,
            product_id
        ).fetch_all(&self.pool).await?;
        
        Ok(result)
    }

    // Dashboard operations
    pub async fn get_dashboard_stats(&self) -> Result<DashboardStats, sqlx::Error> {
        // Get total products
        let total_products = sqlx::query_scalar!(
            "SELECT COUNT(*) as count FROM products"
        )
        .fetch_one(&self.pool)
        .await?
        .unwrap_or(0);

        // Get total tasks
        let total_tasks = sqlx::query_scalar!(
            "SELECT COUNT(*) as count FROM generation_tasks"
        )
        .fetch_one(&self.pool)
        .await?
        .unwrap_or(0);

        // Get successful tasks
        let successful_tasks = sqlx::query_scalar!(
            "SELECT COUNT(*) as count FROM generation_tasks WHERE status = 'success'"
        )
        .fetch_one(&self.pool)
        .await?
        .unwrap_or(0);

        // Get failed tasks
        let failed_tasks = sqlx::query_scalar!(
            "SELECT COUNT(*) as count FROM generation_tasks WHERE status = 'failed'"
        )
        .fetch_one(&self.pool)
        .await?
        .unwrap_or(0);

        Ok(DashboardStats {
            total_products,
            total_tasks,
            successful_tasks,
            failed_tasks,
        })
    }

    // Brand Profile operations
    pub async fn create_brand_profile(&self, brand: CreateBrandProfile) -> Result<BrandProfile, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        
        let result = sqlx::query!(
            r#"INSERT INTO brand_profiles (id, user_id, logo, brand_color, font, tone_of_voice, banned_words, banned_visuals, created_at, updated_at) 
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $9)"#,
            id,
            brand.user_id,
            brand.logo,
            brand.brand_color,
            brand.font,
            brand.tone_of_voice,
            brand.banned_words,
            brand.banned_visuals,
            now
        ).execute(&self.pool).await?;
        
        Ok(BrandProfile {
            id,
            user_id: brand.user_id,
            logo: brand.logo,
            brand_color: brand.brand_color,
            font: brand.font,
            tone_of_voice: brand.tone_of_voice,
            banned_words: brand.banned_words,
            banned_visuals: brand.banned_visuals,
            created_at: now.to_string(),
            updated_at: now.to_string(),
        })
    }

    pub async fn get_brand_profile(&self, id: String) -> Result<Option<BrandProfile>, sqlx::Error> {
        let result = sqlx::query_as!(
            BrandProfile,
            r#"SELECT id, user_id, logo, brand_color, font, tone_of_voice, banned_words, banned_visuals, created_at, updated_at 
               FROM brand_profiles WHERE id = $1"#,
            id
        ).fetch_optional(&self.pool).await?;
        
        Ok(result)
    }

    pub async fn update_brand_profile(&self, id: String, update_data: UpdateBrandProfile) -> Result<Option<BrandProfile>, sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        let result = sqlx::query_as!(
            BrandProfile,
            r#"UPDATE brand_profiles SET 
                logo = COALESCE($2, logo), 
                brand_color = COALESCE($3, brand_color), 
                font = COALESCE($4, font), 
                tone_of_voice = COALESCE($5, tone_of_voice), 
                banned_words = COALESCE($6, banned_words), 
                banned_visuals = COALESCE($7, banned_visuals), 
                updated_at = $8 
               WHERE id = $1 
               RETURNING id, user_id, logo, brand_color, font, tone_of_voice, banned_words, banned_visuals, created_at, updated_at"#,
            id,
            update_data.logo,
            update_data.brand_color,
            update_data.font,
            update_data.tone_of_voice,
            update_data.banned_words,
            update_data.banned_visuals,
            now
        ).fetch_optional(&self.pool).await?;
        
        Ok(result)
    }

    pub async fn list_brand_profiles(&self) -> Result<Vec<BrandProfile>, sqlx::Error> {
        let result = sqlx::query_as!(
            BrandProfile,
            r#"SELECT id, user_id, logo, brand_color, font, tone_of_voice, banned_words, banned_visuals, created_at, updated_at 
               FROM brand_profiles ORDER BY created_at DESC"#
        ).fetch_all(&self.pool).await?;
        
        Ok(result)
    }

    // Asset operations
    pub async fn create_asset(&self, task_id: String, asset_type: String, url: String, size: Option<String>, aspect_ratio: Option<String>, locale: Option<String>, version: i32) -> Result<(), sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        
        sqlx::query!(
            r#"INSERT INTO assets (id, task_id, type, url, size, aspect_ratio, locale, version, created_at) 
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
            id,
            task_id,
            asset_type,
            url,
            size,
            aspect_ratio,
            locale,
            version,
            now
        ).execute(&self.pool).await?;
        
        Ok(())
    }

    pub async fn approve_asset(&self, asset_id: String, reviewer_id: String) -> Result<(), sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        sqlx::query!(
            "UPDATE assets SET status = 'approved', reviewed_at = $2, reviewed_by = $3 WHERE id = $1",
            asset_id,
            now,
            reviewer_id
        ).execute(&self.pool).await?;
        
        Ok(())
    }

    pub async fn reject_asset(&self, asset_id: String, reviewer_id: String, notes: String) -> Result<(), sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        sqlx::query!(
            "UPDATE assets SET status = 'rejected', reviewed_at = $2, reviewed_by = $3, review_notes = $4 WHERE id = $1",
            asset_id,
            now,
            reviewer_id,
            notes
        ).execute(&self.pool).await?;
        
        Ok(())
    }

    pub async fn export_asset(&self, asset_id: String) -> Result<(), sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        sqlx::query!(
            "UPDATE assets SET status = 'exported', exported_at = $2 WHERE id = $1",
            asset_id,
            now
        ).execute(&self.pool).await?;
        
        Ok(())
    }

    // Batch Task operations
    pub async fn create_batch_task(&self, name: String, tasks: Vec<String>) -> Result<String, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        let total_count = tasks.len() as i32;
        
        sqlx::query!(
            r#"INSERT INTO batch_tasks (id, name, status, total_count, completed_count, created_at) 
               VALUES ($1, $2, $3, $4, $5, $6)"#,
            id,
            name,
            "pending",
            total_count,
            0,
            now
        ).execute(&self.pool).await?;
        
        // Create batch task items
        for task_id in tasks {
            let item_id = uuid::Uuid::new_v4().to_string();
            sqlx::query!(
                r#"INSERT INTO batch_task_items (id, batch_id, task_id, status, created_at) 
                   VALUES ($1, $2, $3, $4, $5)"#,
                item_id,
                id,
                task_id,
                "pending",
                now
            ).execute(&self.pool).await?;
        }
        
        Ok(id)
    }

    pub async fn update_batch_task_status(&self, id: String, status: String, total_count: i32, completed_count: i32) -> Result<(), sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        sqlx::query!(
            r#"UPDATE batch_tasks SET status = $2, total_count = $3, completed_count = $4, updated_at = $5 WHERE id = $1"#,
            id,
            status,
            total_count,
            completed_count,
            now
        ).execute(&self.pool).await?;
        
        Ok(())
    }

    pub async fn get_batch_task(&self, id: String) -> Result<Option<BatchTask>, sqlx::Error> {
        let result = sqlx::query_as!(
            BatchTask,
            r#"SELECT id, name, status, total_count as total_tasks, completed_count as completed_tasks, 0 as failed_tasks, 
                      NULL as error_message, created_at, updated_at 
               FROM batch_tasks WHERE id = $1"#,
            id
        ).fetch_optional(&self.pool).await?;
        
        Ok(result)
    }

    pub async fn get_batch_task_items(&self, batch_id: String) -> Result<Vec<BatchTaskItem>, sqlx::Error> {
        let result = sqlx::query_as!(
            BatchTaskItem,
            r#"SELECT id, batch_id, task_id, status, created_at 
               FROM batch_task_items WHERE batch_id = $1"#,
            batch_id
        ).fetch_all(&self.pool).await?;
        
        Ok(result)
    }

    pub async fn create_batch_task_item(&self, batch_id: String, task_id: String) -> Result<String, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().naive_utc();
        
        sqlx::query!(
            r#"INSERT INTO batch_task_items (id, batch_id, task_id, status, created_at) 
               VALUES ($1, $2, $3, $4, $5)"#,
            id,
            batch_id,
            task_id,
            "pending",
            now
        ).execute(&self.pool).await?;
        
        Ok(id)
    }

    pub async fn update_batch_task_item_status(&self, id: String, status: String) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "UPDATE batch_task_items SET status = $1 WHERE id = $2",
            status,
            id
        ).execute(&self.pool).await?;
        
        Ok(())
    }

    // Audit workflow operations
    pub async fn approve_task(&self, task_id: String, reviewer_id: String, notes: Option<String>) -> Result<(), sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        sqlx::query!(
            "UPDATE generation_tasks SET status = 'success', reviewed_at = $2, reviewed_by = $3, review_notes = COALESCE($4, review_notes) WHERE id = $1",
            task_id,
            now,
            reviewer_id,
            notes
        ).execute(&self.pool).await?;
        
        Ok(())
    }

    pub async fn reject_task(&self, task_id: String, reviewer_id: String, notes: String) -> Result<(), sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        sqlx::query!(
            "UPDATE generation_tasks SET status = 'failed', reviewed_at = $2, reviewed_by = $3, review_notes = $4 WHERE id = $1",
            task_id,
            now,
            reviewer_id,
            notes
        ).execute(&self.pool).await?;
        
        Ok(())
    }

    pub async fn export_task(&self, task_id: String) -> Result<(), sqlx::Error> {
        let now = chrono::Utc::now().naive_utc();
        
        sqlx::query!(
            "UPDATE generation_tasks SET status = 'exported', exported_at = $2 WHERE id = $1",
            task_id,
            now
        ).execute(&self.pool).await?;
        
        Ok(())
    }

    pub async fn get_audit_history_by_task(&self, task_id: String) -> Result<Vec<AuditHistory>, sqlx::Error> {
        let result = sqlx::query_as!(
            AuditHistory,
            r#"SELECT id, task_id, asset_id, action, reviewer_id, notes, created_at 
               FROM audit_history WHERE task_id = $1 ORDER BY created_at DESC"#,
            task_id
        ).fetch_all(&self.pool).await?;
        
        Ok(result)
    }

    pub async fn get_audit_history_by_asset(&self, asset_id: String) -> Result<Vec<AuditHistory>, sqlx::Error> {
        let result = sqlx::query_as!(
            AuditHistory,
            r#"SELECT id, task_id, asset_id, action, reviewer_id, notes, created_at 
               FROM audit_history WHERE asset_id = $1 ORDER BY created_at DESC"#,
            asset_id
        ).fetch_all(&self.pool).await?;
        
        Ok(result)
    }
}
