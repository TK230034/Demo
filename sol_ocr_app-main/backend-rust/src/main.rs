mod db;
mod handlers;
mod models;
mod routes;
mod services;
mod error;
mod state;

use db::operations::DbPool;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing_subscriber;
use state::AppState;

#[tokio::main]
async fn main() {
    // ロギング設定
    tracing_subscriber::fmt::init();

    // DB接続
    let db_path = "ocr_results.db";
    let db_pool = DbPool::new(db_path).expect("Failed to initialize database");
    
    let shared_state = Arc::new(AppState {
        db: db_pool,
    });

    // ルーター設定
    let app = routes::create_router(shared_state);

    // サーバー起動
    let addr = SocketAddr::from(([127, 0, 0, 1], 8000));
    println!("Rust API listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
