use sqlx::SqlitePool;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Serialize, Deserialize, sqlx::FromRow)]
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

#[derive(Serialize, Deserialize)]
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

#[derive(Serialize, Deserialize)]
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

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct GenerationTask {
    pub id: Uuid,
    pub product_id: Uuid,
    pub task_type: String,
    pub status: String,
    pub input: serde_json::Value,
    pub output: Option<serde_json::Value>,
    pub error_message: Option<String>,
    pub retry_count: i32,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct BatchTask {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub total_count: i32,
    pub completed_count: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct BatchTaskItem {
    pub id: Uuid,
    pub batch_id: Uuid,
    pub task_id: Uuid,
    pub status: String,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
pub struct AuditHistory {
    pub id: String,
    pub task_id: Option<String>,
    pub asset_id: Option<String>,
    pub action: String,
    pub reviewer_id: String,
    pub notes: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize)]
pub struct CreateGenerationTask {
    pub product_id: Uuid,
    pub task_type: String,
    pub input: serde_json::Value,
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

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct CreativeStrategy {
    pub id: Uuid,
    pub product_id: Uuid,
    pub hook: String,
    pub core_message: String,
    pub scene_plan: String,
    pub shot_plan: String,
    pub emotion_tone: String,
    pub cta: String,
    pub score: i32,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize)]
pub struct GenerateStrategyRequest {
    pub product_id: Uuid,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct PromptTemplate {
    pub id: Uuid,
    pub name: String,
    pub content: String,
    pub platform: Option<String>,
    pub locale: Option<String>,
    pub status: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize)]
pub struct CreatePromptTemplate {
    pub name: String,
    pub content: String,
    pub platform: Option<String>,
    pub locale: Option<String>,
    pub status: String,
}

#[derive(Serialize, Deserialize)]
pub struct UpdatePromptTemplate {
    pub name: Option<String>,
    pub content: Option<String>,
    pub platform: Option<String>,
    pub locale: Option<String>,
    pub status: Option<String>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct BrandProfile {
    pub id: Uuid,
    pub logo: String,
    pub brand_color: String,
    pub font: String,
    pub tone_of_voice: String,
    pub banned_words: String,
    pub banned_visuals: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize)]
pub struct CreateBrandProfile {
    pub logo: String,
    pub brand_color: String,
    pub font: String,
    pub tone_of_voice: String,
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

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct Asset {
    pub id: String,
    pub task_id: String,
    pub asset_type: String,
    pub url: String,
    pub size: String,
    pub aspect_ratio: String,
    pub locale: String,
    pub version: i32,
    pub status: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize)]
pub struct GeneratedPrompt {
    pub id: String,
    pub product_id: String,
    pub prompt_type: String,
    pub platform: String,
    pub locale: String,
    pub content: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize)]
pub struct CreateGeneratedPrompt {
    pub product_id: String,
    pub prompt_type: String,
    pub platform: String,
    pub locale: String,
    pub content: String,
    pub status: String,
}

pub struct Database {
    pub pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        // SQLite连接池配置
        let max_connections = std::env::var("DB_POOL_MAX_CONNECTIONS")
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(5);
        
        // 创建SQLite连接池
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(max_connections)
            .after_connect(|conn, _meta| {
                Box::pin(async move {
                    // 为每个连接禁用外键约束
                    sqlx::query("PRAGMA foreign_keys = OFF")
                        .execute(conn)
                        .await?;
                    Ok(())
                })
            })
            .connect(database_url)
            .await?;
        
        Ok(Self { pool })
    }

    // Product operations
    pub async fn create_product(&self, product: CreateProduct) -> Result<Product, sqlx::Error> {
        let id = uuid::Uuid::new_v4();
        let now = chrono::Utc::now();
        
        let user_id = product.user_id.unwrap_or_else(|| {
            // 默认使用数据库中存在的用户ID，避免外键约束错误
            uuid::Uuid::parse_str("70e01181-069c-4128-951e-d6e840a28e4f").unwrap()
        });
        
        sqlx::query(
            "INSERT INTO products (id, user_id, brand_id, name, category, sell_points, market, language, images, link, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(id.to_string())
        .bind(user_id.to_string())
        .bind(product.brand_id.map(|u| u.to_string()))
        .bind(&product.name)
        .bind(&product.category)
        .bind(&product.sell_points)
        .bind(&product.market)
        .bind(&product.language)
        .bind(&product.images)
        .bind(&product.link)
        .bind(now.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(&self.pool)
        .await?;
        
        Ok(Product {
            id,
            user_id: Some(user_id),
            brand_id: product.brand_id,
            name: product.name,
            category: product.category,
            sell_points: product.sell_points,
            market: product.market,
            language: product.language,
            images: product.images,
            link: product.link,
            created_at: Some(now),
            updated_at: Some(now),
        })
    }

    pub async fn get_product(&self, id: Uuid) -> Result<Option<Product>, sqlx::Error> {
        let result = sqlx::query_as::<_, Product>(
            "SELECT id, user_id, name, category, sell_points, market, language, images, link, brand_id, created_at, updated_at FROM products WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(result)
    }

    pub async fn update_product(&self, id: Uuid, update_data: UpdateProduct) -> Result<Option<Product>, sqlx::Error> {
        let now = chrono::Utc::now();
        
        let result = sqlx::query_as::<_, Product>(
            "UPDATE products SET user_id = COALESCE($1, user_id), brand_id = COALESCE($2, brand_id), name = COALESCE($3, name), category = COALESCE($4, category), sell_points = COALESCE($5, sell_points), market = COALESCE($6, market), language = COALESCE($7, language), images = COALESCE($8, images), link = COALESCE($9, link), updated_at = $10 WHERE id = $11 RETURNING id, user_id, brand_id, name, category, sell_points, market, language, images, link, created_at, updated_at",
        )
        .bind(update_data.user_id)
        .bind(update_data.brand_id)
        .bind(update_data.name)
        .bind(update_data.category)
        .bind(update_data.sell_points)
        .bind(update_data.market)
        .bind(update_data.language)
        .bind(update_data.images)
        .bind(update_data.link)
        .bind(now)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(result)
    }

    pub async fn delete_product(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM products WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }

    pub async fn list_products(&self) -> Result<Vec<Product>, sqlx::Error> {
        let result = sqlx::query_as::<_, Product>(
            "SELECT id, user_id, name, category, sell_points, market, language, images, link, brand_id, created_at, updated_at FROM products ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(result)
    }

    // Generation Task operations
    pub async fn create_generation_task(&self, task: CreateGenerationTask) -> Result<GenerationTask, sqlx::Error> {
        let id = uuid::Uuid::new_v4();
        let now = chrono::Utc::now();
        
        let user_id = uuid::Uuid::nil(); // TODO: Get from auth context
        
        let _result = sqlx::query(
            "INSERT INTO generation_tasks (id, product_id, user_id, type, status, input, created_at) VALUES ($1, $2, $3, $4, $5::text::task_status, $6, $7)",
        )
        .bind(id)
        .bind(task.product_id)
        .bind(user_id)
        .bind(&task.task_type)
        .bind("pending".to_string())
        .bind(&task.input)
        .bind(now)
        .execute(&self.pool)
        .await?;
        
        Ok(GenerationTask {
            id,
            product_id: task.product_id,
            task_type: task.task_type,
            status: "pending".to_string(),
            input: task.input,
            output: None,
            error_message: None,
            retry_count: 0,
            created_at: Some(now),
        })
    }

    pub async fn get_generation_task(&self, id: Uuid) -> Result<Option<GenerationTask>, sqlx::Error> {
        let result = sqlx::query_as::<_, GenerationTask>(
            "SELECT id, product_id, type as task_type, status::text, input, output, error_message, retry_count, created_at FROM generation_tasks WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(result)
    }

    pub async fn update_generation_task_status(&self, id: Uuid, status: String, output: Option<serde_json::Value>, error_message: Option<String>) -> Result<Option<GenerationTask>, sqlx::Error> {
        let now = chrono::Utc::now();
        
        let result = sqlx::query_as::<_, GenerationTask>(
            "UPDATE generation_tasks SET status = $1::text::task_status, output = COALESCE($2, output), error_message = COALESCE($3, error_message), created_at = $4 WHERE id = $5 RETURNING id, product_id, type as task_type, status::text, input, output, error_message, retry_count, created_at",
        )
        .bind(status)
        .bind(output)
        .bind(error_message)
        .bind(now)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(result)
    }

    pub async fn list_generation_tasks(&self) -> Result<Vec<GenerationTask>, sqlx::Error> {
        let result = sqlx::query_as::<_, GenerationTask>(
            "SELECT id, product_id, type as task_type, status::text, input, output, error_message, retry_count, created_at FROM generation_tasks ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(result)
    }

    // Product Understanding operations
    pub async fn generate_product_understanding(&self, product_id: Uuid) -> Result<ProductUnderstanding, sqlx::Error> {
        let product = self.get_product(product_id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)?;
        
        // Generate understanding based on product attributes
        let category = product.category;
        let sub_category = match category.as_str() {
            "electronics" => "audio_devices",
            "clothing" => "apparel",
            _ => "other",
        }
        .to_string();

        let understanding = ProductUnderstanding {
            category,
            sub_category,
            audience: "tech_savvy_consumers".to_string(),
            use_scene: "daily_use".to_string(),
            price_level: "medium".to_string(),
            visual_style: "modern_clean".to_string(),
            platform_priority: "tiktok_amazon".to_string(),
            risk_notes: "check_compatibility".to_string(),
        };
        
        Ok(understanding)
    }

    // Creative Strategy operations
    pub async fn create_creative_strategy(&self, strategy: &GenerateStrategyRequest) -> Result<CreativeStrategy, sqlx::Error> {
        let id = uuid::Uuid::new_v4();
        let now = chrono::Utc::now();
        
        // First get product understanding
        let understanding = self.generate_product_understanding(strategy.product_id).await?;
        
        // Generate strategy based on understanding
        let hook = format!("{} meets {}", understanding.category, understanding.use_scene);
        let core_message = format!("Experience {} with our {}", understanding.use_scene, understanding.category);
        let scene_plan = serde_json::to_string(&vec![understanding.use_scene.clone()]).unwrap();
        let shot_plan = serde_json::to_string(&vec!["close-up of product".to_string(), "user in scene".to_string()]).unwrap();
        
        sqlx::query(
            "INSERT INTO creative_strategies (id, product_id, hook, core_message, scene_plan, shot_plan, emotion_tone, cta, score, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(id)
        .bind(strategy.product_id)
        .bind(&hook)
        .bind(&core_message)
        .bind(&scene_plan)
        .bind(&shot_plan)
        .bind(&understanding.visual_style)
        .bind("Buy now and enjoy")
        .bind(85)
        .bind(now)
        .execute(&self.pool)
        .await?;
        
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
            created_at: Some(now),
        })
    }

    /// 生成 3 个不同的创意策略
    pub async fn create_multiple_creative_strategies(&self, request: GenerateStrategyRequest) -> Result<Vec<CreativeStrategy>, sqlx::Error> {
        // 获取产品理解
        let understanding = self.generate_product_understanding(request.product_id).await?;
        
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
            let id = uuid::Uuid::new_v4();
            let now = chrono::Utc::now();
            
            let scene_plan_json = serde_json::to_string(&scene_plan).unwrap();
            let shot_plan_json = serde_json::to_string(&shot_plan).unwrap();
            
            sqlx::query(
                "INSERT INTO creative_strategies (id, product_id, hook, core_message, scene_plan, shot_plan, emotion_tone, cta, score, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
            )
            .bind(id)
            .bind(request.product_id)
            .bind(&hook)
            .bind(&core_message)
            .bind(&scene_plan_json)
            .bind(&shot_plan_json)
            .bind(&emotion_tone)
            .bind(&cta)
            .bind(85)
            .bind(now)
            .execute(&self.pool)
            .await?;
            
            strategies.push(CreativeStrategy {
                id,
                product_id: request.product_id,
                hook,
                core_message,
                scene_plan: scene_plan_json,
                shot_plan: shot_plan_json,
                emotion_tone,
                cta,
                score: 85,
                created_at: Some(now),
            });
        }
        
        Ok(strategies)
    }

    pub async fn get_strategies_for_product(&self, product_id: Uuid) -> Result<Vec<CreativeStrategy>, sqlx::Error> {
        let result = sqlx::query_as::<_, CreativeStrategy>(
            "SELECT id, product_id, hook, core_message, scene_plan, shot_plan, emotion_tone, cta, score, created_at FROM creative_strategies WHERE product_id = $1 ORDER BY created_at DESC",
        )
        .bind(product_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(result)
    }

    // Dashboard operations
    pub async fn get_dashboard_stats(&self) -> Result<DashboardStats, sqlx::Error> {
        // Get total products
        let total_products: Option<i64> = sqlx::query_scalar(
            "SELECT COUNT(*) as count FROM products",
        )
        .fetch_one(&self.pool)
        .await?;

        // Get total tasks
        let total_tasks: Option<i64> = sqlx::query_scalar(
            "SELECT COUNT(*) as count FROM generation_tasks",
        )
        .fetch_one(&self.pool)
        .await?;

        // Get successful tasks
        let successful_tasks: Option<i64> = sqlx::query_scalar(
            "SELECT COUNT(*) as count FROM generation_tasks WHERE status = 'success'",
        )
        .fetch_one(&self.pool)
        .await?;

        // Get failed tasks
        let failed_tasks: Option<i64> = sqlx::query_scalar(
            "SELECT COUNT(*) as count FROM generation_tasks WHERE status = 'failed'",
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(DashboardStats {
            total_products: total_products.unwrap_or(0),
            total_tasks: total_tasks.unwrap_or(0),
            successful_tasks: successful_tasks.unwrap_or(0),
            failed_tasks: failed_tasks.unwrap_or(0),
        })
    }

    // Prompt Template operations
    pub async fn create_prompt_template(&self, template: CreatePromptTemplate) -> Result<PromptTemplate, sqlx::Error> {
        let id = uuid::Uuid::new_v4();
        let now = chrono::Utc::now();

        let name = template.name;
        let content = template.content;
        let platform = template.platform;
        let locale = template.locale;
        let status = template.status;

        // `sqlx::Query::bind` consumes the bound value, so clone where we need
        // to use the same data twice (type + name) and again for the returned struct.
        let name_for_type = name.clone();
        let name_for_insert = name.clone();

        let _result = sqlx::query(
            "INSERT INTO prompt_templates (id, type, name, content, platform, locale, status, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7::text::template_status, $8)",
        )
        .bind(id)
        .bind(name_for_type)
        .bind(name_for_insert)
        .bind(content.clone())
        .bind(platform.clone())
        .bind(locale.clone())
        .bind(status.clone())
        .bind(now)
        .execute(&self.pool)
        .await?;
        
        Ok(PromptTemplate {
            id,
            name,
            content,
            platform,
            locale,
            status,
            created_at: Some(now),
        })
    }

    pub async fn get_prompt_template(&self, id: Uuid) -> Result<Option<PromptTemplate>, sqlx::Error> {
        let result = sqlx::query_as::<_, PromptTemplate>(
            "SELECT id, type as name, content, platform, locale, status::text, created_at FROM prompt_templates WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(result)
    }

    pub async fn update_prompt_template(&self, id: Uuid, update_data: UpdatePromptTemplate) -> Result<Option<PromptTemplate>, sqlx::Error> {
        let result = sqlx::query_as::<_, PromptTemplate>(
            "UPDATE prompt_templates SET name = COALESCE($1, name), content = COALESCE($2, content), platform = COALESCE($3, platform), locale = COALESCE($4, locale), status = COALESCE($5::text, status::text)::template_status WHERE id = $6 RETURNING id, type as name, content, platform, locale, status::text, created_at",
        )
        .bind(update_data.name)
        .bind(update_data.content)
        .bind(update_data.platform)
        .bind(update_data.locale)
        .bind(update_data.status)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(result)
    }

    pub async fn list_prompt_templates(&self) -> Result<Vec<PromptTemplate>, sqlx::Error> {
        let result = sqlx::query_as::<_, PromptTemplate>(
            "SELECT id, type as name, content, platform, locale, status::text, created_at FROM prompt_templates ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(result)
    }

    // Brand Profile operations
    pub async fn create_brand_profile(&self, brand: CreateBrandProfile) -> Result<BrandProfile, sqlx::Error> {
        let id = uuid::Uuid::new_v4();
        let now = chrono::Utc::now();
        
        let _result = sqlx::query(
            "INSERT INTO brand_profiles (id, user_id, logo, brand_color, font, tone_of_voice, banned_words, banned_visuals, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(id)
        .bind(uuid::Uuid::nil()) // TODO: Get from auth context
        .bind(&brand.logo)
        .bind(&brand.brand_color)
        .bind(&brand.font)
        .bind(&brand.tone_of_voice)
        .bind(&brand.banned_words)
        .bind(&brand.banned_visuals)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;
        
        Ok(BrandProfile {
            id,
            logo: brand.logo,
            brand_color: brand.brand_color,
            font: brand.font,
            tone_of_voice: brand.tone_of_voice,
            banned_words: brand.banned_words,
            banned_visuals: brand.banned_visuals,
            created_at: Some(now),
        })
    }

    pub async fn get_brand_profile(&self, id: Uuid) -> Result<Option<BrandProfile>, sqlx::Error> {
        let result = sqlx::query_as::<_, BrandProfile>(
            "SELECT id, logo, brand_color, font, tone_of_voice, banned_words, banned_visuals, created_at FROM brand_profiles WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(result)
    }

    pub async fn update_brand_profile(&self, id: Uuid, update_data: UpdateBrandProfile) -> Result<Option<BrandProfile>, sqlx::Error> {
        let _now = chrono::Utc::now().to_rfc3339();
        
        let result = sqlx::query_as::<_, BrandProfile>(
            "UPDATE brand_profiles SET logo = COALESCE($1, logo), brand_color = COALESCE($2, brand_color), font = COALESCE($3, font), tone_of_voice = COALESCE($4, tone_of_voice), banned_words = COALESCE($5, banned_words), banned_visuals = COALESCE($6, banned_visuals) WHERE id = $7 RETURNING id, logo, brand_color, font, tone_of_voice, banned_words, banned_visuals, created_at",
        )
        .bind(update_data.logo)
        .bind(update_data.brand_color)
        .bind(update_data.font)
        .bind(update_data.tone_of_voice)
        .bind(update_data.banned_words)
        .bind(update_data.banned_visuals)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(result)
    }

pub async fn list_brand_profiles(&self) -> Result<Vec<BrandProfile>, sqlx::Error> {
    let result = sqlx::query_as::<_, BrandProfile>(
        "SELECT id, logo, brand_color, font, tone_of_voice, banned_words, banned_visuals, created_at FROM brand_profiles ORDER BY created_at DESC",
    )
    .fetch_all(&self.pool)
    .await?;
    
    Ok(result)
}

pub async fn create_asset(&self, task_id: String, asset_type: String, url: String, size: String, aspect_ratio: String, _content: Option<String>, version: i32, status: String) -> Result<(), sqlx::Error> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now();
    
    let _result = sqlx::query(
        "INSERT INTO assets (id, task_id, type, url, size, aspect_ratio, locale, version, status, created_at) VALUES ($1, $2, $3::text::asset_type, $4, $5, $6, $7, $8, $9::text, $10)",
    )
    .bind(id)
    .bind(task_id)
    .bind(asset_type)
    .bind(url)
    .bind(size)
    .bind(aspect_ratio)
    .bind("en") // default locale
    .bind(version)
    .bind(status)
    .bind(now)
    .execute(&self.pool)
    .await?;
    
    // TODO: If content is provided, we might need to store it elsewhere or handle it differently
    // For now, we skip storing content as asset_content table doesn't exist
    
    Ok(())
}

pub async fn get_asset(&self, id: String) -> Result<Option<Asset>, sqlx::Error> {
    let result = sqlx::query_as::<_, Asset>(
        "SELECT id, task_id, type::text as asset_type, url, size, aspect_ratio, locale, version, status::text, created_at FROM assets WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&self.pool)
    .await?;
    
    Ok(result)
}

pub async fn export_asset(&self, asset_id: String) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE assets SET status = $1::text WHERE id = $2")
        .bind("exported")
        .bind(asset_id)
        .execute(&self.pool)
        .await?;
    
    Ok(())
}



// Batch Task operations
pub async fn create_batch_task(&self, id: Uuid, name: String, status: String, total_count: i32, completed_count: i32, created_at: Option<DateTime<Utc>>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO batch_tasks (id, name, status, total_count, completed_count, created_at) VALUES ($1, $2, $3, $4, $5, $6)"
    )
    .bind(id)
    .bind(name)
    .bind(status)
    .bind(total_count)
    .bind(completed_count)
    .bind(created_at)
    .execute(&self.pool)
    .await?;
    
    Ok(())
}

pub async fn update_batch_task_status(&self, id: Uuid, status: String, total_count: i32, completed_count: i32, _error_message: Option<String>, _updated_at: Option<DateTime<Utc>>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE batch_tasks SET status = $1, total_count = COALESCE($2, total_count), completed_count = COALESCE($3, completed_count) WHERE id = $4"
    )
    .bind(status)
    .bind(total_count)
    .bind(completed_count)
    .bind(id)
    .execute(&self.pool)
    .await?;
    
    Ok(())
}

pub async fn get_batch_task(&self, id: Uuid) -> Result<Option<BatchTask>, sqlx::Error> {
    let result = sqlx::query_as::<_, BatchTask>(
        "SELECT id, name, status, total_count, completed_count, created_at FROM batch_tasks WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&self.pool)
    .await?;
    
    Ok(result)
}

pub async fn get_batch_task_items(&self, batch_id: Uuid) -> Result<Vec<BatchTaskItem>, sqlx::Error> {
    let result = sqlx::query_as::<_, BatchTaskItem>(
        "SELECT id, batch_id, task_id, status, error_message, created_at FROM batch_task_items WHERE batch_id = $1"
    )
    .bind(batch_id)
    .fetch_all(&self.pool)
    .await?;
    
    Ok(result)
}

pub async fn create_batch_task_item(&self, id: Uuid, batch_id: Uuid, task_id: Uuid, status: String, created_at: Option<DateTime<Utc>>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO batch_task_items (id, batch_id, task_id, status, created_at) VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(id)
    .bind(batch_id)
    .bind(task_id)
    .bind(status)
    .bind(created_at)
    .execute(&self.pool)
    .await?;
    
    Ok(())
}

pub async fn update_batch_task_item_status(&self, id: Uuid, status: String) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE batch_task_items SET status = $1 WHERE id = $2"
    )
    .bind(status)
    .bind(id)
    .execute(&self.pool)
    .await?;
    
    Ok(())
}

    // 审核流程相关函数 - 已禁用，因为数据库 schema 中没有这些表
    // pub async fn approve_task(&self, task_id: String, reviewer_id: String, notes: Option<String>) -> Result<(), sqlx::Error>
    // pub async fn reject_task(&self, task_id: String, reviewer_id: String, notes: String) -> Result<(), sqlx::Error>
    // pub async fn approve_asset(&self, asset_id: String, reviewer_id: String) -> Result<(), sqlx::Error>
    // pub async fn reject_asset(&self, asset_id: String, reviewer_id: String, notes: String) -> Result<(), sqlx::Error>
    // pub async fn export_task(&self, task_id: String) -> Result<(), sqlx::Error>
    // pub async fn get_audit_history_by_task(&self, task_id: String) -> Result<Vec<AuditHistory>, sqlx::Error>
    // pub async fn get_audit_history_by_asset(&self, asset_id: String) -> Result<Vec<AuditHistory>, sqlx::Error>

    pub async fn create_generated_prompt(&self, prompt: &CreateGeneratedPrompt) -> Result<GeneratedPrompt, sqlx::Error> {
        let id = uuid::Uuid::new_v4();
        let now = chrono::Utc::now();
        
        sqlx::query(
            "INSERT INTO generated_prompts (id, product_id, prompt_type, platform, locale, content, status, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(id)
        .bind(&prompt.product_id)
        .bind(&prompt.prompt_type)
        .bind(&prompt.platform)
        .bind(&prompt.locale)
        .bind(&prompt.content)
        .bind(&prompt.status)
        .bind(now)
        .execute(&self.pool)
        .await?;
        
        Ok(GeneratedPrompt {
            id: id.to_string(),
            product_id: prompt.product_id.clone(),
            prompt_type: prompt.prompt_type.clone(),
            platform: prompt.platform.clone(),
            locale: prompt.locale.clone(),
            content: prompt.content.clone(),
            created_at: Some(now),
        })
    }

    pub async fn count_feedback_by_type(&self, action_type: String, since: chrono::DateTime<Utc>) -> Result<i64, sqlx::Error> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM feedback_records WHERE action_type = $1 AND created_at >= $2"
        )
        .bind(&action_type)
        .bind(since)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(count)
    }

    pub async fn count_feedback_in_range(&self, action_type: String, start: chrono::DateTime<Utc>, end: chrono::DateTime<Utc>) -> Result<i64, sqlx::Error> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM feedback_records WHERE action_type = $1 AND created_at >= $2 AND created_at < $3"
        )
        .bind(&action_type)
        .bind(start)
        .bind(end)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(count)
    }

    pub async fn count_feedback_for_asset(&self, asset_id: String, action_type: String, since: chrono::DateTime<Utc>) -> Result<i64, sqlx::Error> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM feedback_records WHERE asset_id = $1 AND action_type = $2 AND created_at >= $3"
        )
        .bind(&asset_id)
        .bind(&action_type)
        .bind(since)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(count)
    }

    pub async fn get_top_assets_by_performance(&self, since: chrono::DateTime<Utc>, limit: i64) -> Result<Vec<(String, String, String, i64, i64, i64)>, sqlx::Error> {
        let results = sqlx::query_as::<_, Record>(
            r#"
            SELECT 
                a.id as asset_id,
                a.type::text as asset_type,
                p.name as product_name,
                COALESCE(SUM(CASE WHEN fr.action_type = 'view' THEN 1 ELSE 0 END), 0) as views,
                COALESCE(SUM(CASE WHEN fr.action_type = 'click' THEN 1 ELSE 0 END), 0) as clicks,
                COALESCE(SUM(CASE WHEN fr.action_type = 'conversion' THEN 1 ELSE 0 END), 0) as conversions
            FROM assets a
            LEFT JOIN feedback_records fr ON a.id = fr.asset_id AND fr.created_at >= $1
            LEFT JOIN generation_tasks gt ON a.task_id::text = gt.id::text
            LEFT JOIN products p ON gt.product_id = p.id
            GROUP BY a.id, a.type, p.name
            ORDER BY 
                COALESCE(SUM(CASE WHEN fr.action_type = 'click' THEN 1 ELSE 0 END), 0) DESC,
                COALESCE(SUM(CASE WHEN fr.action_type = 'view' THEN 1 ELSE 0 END), 0) DESC
            LIMIT $2
            "#,
        )
        .bind(since)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(results.into_iter().map(|r| (
            r.asset_id.unwrap_or_default(),
            r.asset_type.unwrap_or_default(),
            r.product_name.unwrap_or_default(),
            r.views.unwrap_or(0),
            r.clicks.unwrap_or(0),
            r.conversions.unwrap_or(0),
        )).collect())
    }

    pub async fn create_feedback_record(
        &self,
        id: String,
        asset_id: String,
        user_id: String,
        action_type: String,
        value: Option<f64>,
        metadata: Option<serde_json::Value>,
        created_at: chrono::DateTime<Utc>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO feedback_records (id, asset_id, user_id, action_type, value, metadata, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(id)
        .bind(asset_id)
        .bind(user_id)
        .bind(action_type)
        .bind(value)
        .bind(metadata)
        .bind(created_at)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
}

#[derive(Debug, sqlx::FromRow)]
struct Record {
    asset_id: Option<String>,
    asset_type: Option<String>,
    product_name: Option<String>,
    views: Option<i64>,
    clicks: Option<i64>,
    conversions: Option<i64>,
}

#[derive(sqlx::FromRow)]
struct ProductAssets {
    asset_id: String,
    asset_type: String,
    product_name: String,
    views: i64,
    clicks: i64,
    conversions: i64,
}
