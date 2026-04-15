use rusqlite::{params, Connection, Result};
use std::sync::{Arc, Mutex};
use crate::models::ocr_result::{OcrResult, UpdateRequest, OcrServiceResponse};

#[derive(Clone)]
pub struct DbPool {
    conn: Arc<Mutex<Connection>>,
}

impl DbPool {
    pub fn new(db_path: &str) -> Result<Self> {
        let conn = Connection::open(db_path)?;

        // WALモード有効化（同時アクセス改善）
        conn.execute_batch("PRAGMA journal_mode=WAL;")?;
        
        // 外部キー制約有効化
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;

        // テーブル作成（マイグレーション）
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS ocr_results (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                filename TEXT NOT NULL,
                file_path TEXT,
                file_size INTEGER,
                vehicle_number TEXT,
                pickup_location TEXT,
                delivery_location TEXT,
                delivery_destination TEXT,
                status TEXT NOT NULL DEFAULT 'processing',
                error_message TEXT,
                processing_time REAL,
                created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            CREATE INDEX IF NOT EXISTS idx_created_at ON ocr_results(created_at DESC);
            CREATE INDEX IF NOT EXISTS idx_vehicle_number ON ocr_results(vehicle_number);
            CREATE INDEX IF NOT EXISTS idx_status ON ocr_results(status);
            CREATE INDEX IF NOT EXISTS idx_status_created ON ocr_results(status, created_at DESC);
            ",
        )?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }
    
    // For testing: create in-memory database
    #[allow(dead_code)]
    pub fn new_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS ocr_results (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                filename TEXT NOT NULL,
                file_path TEXT,
                file_size INTEGER,
                vehicle_number TEXT,
                pickup_location TEXT,
                delivery_location TEXT,
                delivery_destination TEXT,
                status TEXT NOT NULL DEFAULT 'processing',
                error_message TEXT,
                processing_time REAL,
                created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
            );",
        )?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    #[allow(dead_code)]
    pub fn get_connection(&self) -> Arc<Mutex<Connection>> {
        Arc::clone(&self.conn)
    }
}

// 初期レコード作成
pub async fn insert_initial_record(pool: &DbPool, filename: &str) -> Result<i64> {
    let conn = pool.conn.lock().unwrap();
    conn.execute(
        "INSERT INTO ocr_results (filename, status, created_at, updated_at) VALUES (?1, 'processing', datetime('now'), datetime('now'))",
        params![filename],
    )?;
    Ok(conn.last_insert_rowid())
}

// OCR結果で更新
pub async fn update_with_ocr_result(pool: &DbPool, id: i64, result: &OcrServiceResponse) -> Result<()> {
    let conn = pool.conn.lock().unwrap();
    conn.execute(
        "UPDATE ocr_results 
         SET vehicle_number = ?1, 
             pickup_location = ?2, 
             delivery_location = ?3, 
             delivery_destination = ?4, 
             processing_time = ?5,
             status = 'completed', 
             updated_at = datetime('now')
         WHERE id = ?6",
        params![
            result.vehicle_number,
            result.pickup_location,
            result.delivery_location,
            result.delivery_destination,
            result.processing_time,
            id
        ],
    )?;
    Ok(())
}

// 結果一覧取得
pub async fn get_results(pool: &DbPool, limit: i32, offset: i32) -> Result<Vec<OcrResult>> {
    let conn = pool.conn.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, filename, file_path, file_size, vehicle_number, pickup_location, delivery_location, delivery_destination, status, error_message, processing_time, created_at, updated_at 
         FROM ocr_results 
         ORDER BY created_at DESC 
         LIMIT ?1 OFFSET ?2"
    )?;

    let rows = stmt.query_map(params![limit, offset], |row| {
        Ok(OcrResult {
            id: row.get(0)?,
            filename: row.get(1)?,
            file_path: row.get(2)?,
            file_size: row.get(3)?,
            vehicle_number: row.get(4)?,
            pickup_location: row.get(5)?,
            delivery_location: row.get(6)?,
            delivery_destination: row.get(7)?,
            status: row.get(8)?,
            error_message: row.get(9)?,
            processing_time: row.get(10)?,
            created_at: row.get(11)?,
            updated_at: row.get(12)?,
        })
    })?;

    let mut results = Vec::new();
    for row in rows {
        results.push(row?);
    }
    Ok(results)
}

// 件数取得
pub async fn count_results(pool: &DbPool) -> Result<i32> {
    let conn = pool.conn.lock().unwrap();
    let count: i32 = conn.query_row(
        "SELECT COUNT(*) FROM ocr_results",
        [],
        |row| row.get(0),
    )?;
    Ok(count)
}

// IDで取得
pub async fn get_result_by_id(pool: &DbPool, id: i64) -> Result<OcrResult> {
    let conn = pool.conn.lock().unwrap();
    conn.query_row(
        "SELECT id, filename, file_path, file_size, vehicle_number, pickup_location, delivery_location, delivery_destination, status, error_message, processing_time, created_at, updated_at 
         FROM ocr_results WHERE id = ?1",
        params![id],
        |row| {
            Ok(OcrResult {
                id: row.get(0)?,
                filename: row.get(1)?,
                file_path: row.get(2)?,
                file_size: row.get(3)?,
                vehicle_number: row.get(4)?,
                pickup_location: row.get(5)?,
                delivery_location: row.get(6)?,
                delivery_destination: row.get(7)?,
                status: row.get(8)?,
                error_message: row.get(9)?,
                processing_time: row.get(10)?,
                created_at: row.get(11)?,
                updated_at: row.get(12)?,
            })
        },
    )
}

// 更新
pub async fn update_result(pool: &DbPool, id: i64, update: &UpdateRequest) -> Result<()> {
    let conn = pool.conn.lock().unwrap();
    
    // 値があるフィールドのみ更新するクエリを構築するのは少し面倒なので、
    // ここでは簡略化して、全てのOptionフィールドについて、Someなら更新、Noneなら元の値を維持...
    // しかしSQLでそれをやるのは複雑。
    // 一般的には、一度取得してマージするか、COALESCEを使う。
    // 今回は簡単のため、COALESCE(?1, vehicle_number) のようにする。
    // ただしRust側でOptionを渡すので、Noneの場合はSQLのNULLになる。NULLなら更新しないというロジックが必要。
    
    conn.execute(
        "UPDATE ocr_results 
         SET vehicle_number = COALESCE(?1, vehicle_number),
             pickup_location = COALESCE(?2, pickup_location),
             delivery_location = COALESCE(?3, delivery_location),
             delivery_destination = COALESCE(?4, delivery_destination),
             updated_at = datetime('now')
         WHERE id = ?5",
        params![
            update.vehicle_number,
            update.pickup_location,
            update.delivery_location,
            update.delivery_destination,
            id
        ],
    )?;
    Ok(())
}

// 削除
pub async fn delete_result(pool: &DbPool, id: i64) -> Result<()> {
    let conn = pool.conn.lock().unwrap();
    conn.execute("DELETE FROM ocr_results WHERE id = ?1", params![id])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_db_operations() {
        let pool = DbPool::new_in_memory().unwrap();

        // Insert
        let id = insert_initial_record(&pool, "test.pdf").await.unwrap();
        assert!(id > 0);

        // Get by ID
        let result = get_result_by_id(&pool, id).await.unwrap();
        assert_eq!(result.filename, "test.pdf");
        assert_eq!(result.status, "processing");

        // Update
        let update_data = OcrServiceResponse {
            vehicle_number: Some("品川 500 あ 1234".to_string()),
            pickup_location: Some("Tokyo".to_string()),
            delivery_location: Some("Osaka".to_string()),
            delivery_destination: Some("Kyoto".to_string()),
            processing_time: Some(5.5),
        };
        update_with_ocr_result(&pool, id, &update_data).await.unwrap();

        let updated = get_result_by_id(&pool, id).await.unwrap();
        assert_eq!(updated.status, "completed");
        assert_eq!(updated.vehicle_number, Some("品川 500 あ 1234".to_string()));

        // Count
        let count = count_results(&pool).await.unwrap();
        assert_eq!(count, 1);

        // List
        let list = get_results(&pool, 10, 0).await.unwrap();
        assert_eq!(list.len(), 1);

        // Delete
        delete_result(&pool, id).await.unwrap();
        let count_after = count_results(&pool).await.unwrap();
        assert_eq!(count_after, 0);
    }
}
