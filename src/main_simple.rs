use axum::{routing::get, Router, Json};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use serde::{Deserialize, Serialize};

// Simple in-memory storage for demonstration
struct AppState {
    products: Vec<Product>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            products: vec![
                Product {
                    id: "1".to_string(),
                    name: "Example Product".to_string(),
                    category: "Electronics".to_string(),
                    sell_points: vec!["High quality".to_string()],
                    market: "Global".to_string(),
                    language: "en".to_string(),
                    images: vec![],
                    link: "https://example.com".to_string(),
                    brand_id: None,
                }
            ],
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Product {
    id: String,
    name: String,
    category: String,
    sell_points: Vec<String>,
    market: String,
    language: String,
    images: Vec<String>,
    link: String,
    brand_id: Option<String>,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/products", get(get_products))
        .layer(CorsLayer::permissive());

    let mut port = 3001u16;
    loop {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        println!("trying to listen on {}", addr);

        match tokio::net::TcpListener::bind(addr).await {
            Ok(listener) => {
                println!("listening on {}", addr);
                axum::serve(listener, app).await.unwrap();
                return;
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

async fn get_products() -> Json<Vec<Product>> {
    let state = AppState::default();
    Json(state.products)
}