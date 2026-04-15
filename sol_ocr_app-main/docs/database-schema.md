# データベーススキーマ詳細

## 目次

1. [概要](#概要)
2. [テーブル定義](#テーブル定義)
3. [インデックス](#インデックス)
4. [制約](#制約)
5. [マイグレーション](#マイグレーション)
6. [クエリ例](#クエリ例)

---

## 概要

### データベース情報

- **DB種類**: SQLite 3
- **ファイル名**: `ocr_results.db`
- **配置場所**: `backend-rust/ocr_results.db`
- **文字コード**: UTF-8
- **照合順序**: NOCASE（大文字小文字区別なし）

### 設計方針

1. **シンプルさ**: 必要最小限のテーブル構成
2. **拡張性**: 将来的なカラム追加に対応
3. **パフォーマンス**: 適切なインデックス配置
4. **データ整合性**: 適切な制約設定

---

## テーブル定義

### ocr_results テーブル

**説明**: OCR処理結果を格納するメインテーブル

**DDL**:
```sql
CREATE TABLE ocr_results (
    -- 主キー
    id INTEGER PRIMARY KEY AUTOINCREMENT,

    -- ファイル情報
    filename TEXT NOT NULL,
    file_path TEXT,
    file_size INTEGER,

    -- 抽出データ
    vehicle_number TEXT,
    pickup_location TEXT,
    delivery_location TEXT,
    delivery_destination TEXT,

    -- 処理情報
    status TEXT NOT NULL DEFAULT 'processing',
    error_message TEXT,
    processing_time REAL,

    -- タイムスタンプ
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

**カラム詳細**:

| カラム名 | 型 | NULL | デフォルト | 説明 |
|---------|---|------|----------|------|
| id | INTEGER | NO | AUTO | 処理結果ID（主キー） |
| filename | TEXT | NO | - | 元のファイル名 |
| file_path | TEXT | YES | NULL | ファイル保存パス（一時） |
| file_size | INTEGER | YES | NULL | ファイルサイズ（バイト） |
| vehicle_number | TEXT | YES | NULL | 車番 |
| pickup_location | TEXT | YES | NULL | 引き取り場所 |
| delivery_location | TEXT | YES | NULL | 搬入場所 |
| delivery_destination | TEXT | YES | NULL | 搬入先 |
| status | TEXT | NO | 'processing' | 処理状態 |
| error_message | TEXT | YES | NULL | エラーメッセージ |
| processing_time | REAL | YES | NULL | 処理時間（秒） |
| created_at | DATETIME | NO | CURRENT_TIMESTAMP | 作成日時 |
| updated_at | DATETIME | NO | CURRENT_TIMESTAMP | 更新日時 |

**status カラムの値**:

| 値 | 説明 |
|----|------|
| processing | 処理中 |
| completed | 処理完了 |
| failed | 処理失敗 |

---

## インデックス

### 1. created_at インデックス

**目的**: 作成日時での降順ソート高速化

```sql
CREATE INDEX idx_created_at ON ocr_results(created_at DESC);
```

**使用クエリ**:
```sql
SELECT * FROM ocr_results ORDER BY created_at DESC LIMIT 10;
```

### 2. vehicle_number インデックス

**目的**: 車番での検索高速化

```sql
CREATE INDEX idx_vehicle_number ON ocr_results(vehicle_number);
```

**使用クエリ**:
```sql
SELECT * FROM ocr_results WHERE vehicle_number = '品川 500 あ 1234';
```

### 3. status インデックス

**目的**: ステータスでのフィルタリング高速化

```sql
CREATE INDEX idx_status ON ocr_results(status);
```

**使用クエリ**:
```sql
SELECT * FROM ocr_results WHERE status = 'completed';
```

### 4. 複合インデックス（status + created_at）

**目的**: ステータスフィルタと日時ソートの組み合わせ最適化

```sql
CREATE INDEX idx_status_created ON ocr_results(status, created_at DESC);
```

**使用クエリ**:
```sql
SELECT * FROM ocr_results
WHERE status = 'completed'
ORDER BY created_at DESC
LIMIT 10;
```

---

## 制約

### 主キー制約

```sql
PRIMARY KEY (id)
```

- **目的**: 各レコードの一意性保証
- **自動インクリメント**: AUTOINCREMENT

### NOT NULL 制約

```sql
filename TEXT NOT NULL
status TEXT NOT NULL
created_at DATETIME NOT NULL
updated_at DATETIME NOT NULL
```

- **目的**: 必須カラムのNULL値防止

### CHECK 制約

```sql
ALTER TABLE ocr_results ADD CONSTRAINT chk_status
CHECK (status IN ('processing', 'completed', 'failed'));
```

- **目的**: statusカラムの値を制限

### デフォルト値

```sql
status TEXT NOT NULL DEFAULT 'processing'
created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
```

---

## マイグレーション

### 初期マイグレーション

**ファイル名**: `001_create_ocr_results.sql`

```sql
-- ocr_resultsテーブル作成
CREATE TABLE IF NOT EXISTS ocr_results (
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

-- インデックス作成
CREATE INDEX IF NOT EXISTS idx_created_at ON ocr_results(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_vehicle_number ON ocr_results(vehicle_number);
CREATE INDEX IF NOT EXISTS idx_status ON ocr_results(status);
CREATE INDEX IF NOT EXISTS idx_status_created ON ocr_results(status, created_at DESC);
```

### 将来のマイグレーション例

**ファイル名**: `002_add_confidence_score.sql`

```sql
-- 信頼度スコアカラムを追加
ALTER TABLE ocr_results ADD COLUMN confidence_score REAL;

-- 信頼度スコアのインデックス
CREATE INDEX IF NOT EXISTS idx_confidence ON ocr_results(confidence_score);
```

### マイグレーション実行（Rust）

```rust
use rusqlite::{Connection, Result};

pub fn run_migrations(conn: &Connection) -> Result<()> {
    // マイグレーション001
    conn.execute_batch(include_str!("../../migrations/001_create_ocr_results.sql"))?;

    // 将来的なマイグレーション
    // conn.execute_batch(include_str!("../../migrations/002_add_confidence_score.sql"))?;

    Ok(())
}
```

---

## クエリ例

### INSERT

**新規レコード作成**:
```sql
INSERT INTO ocr_results (filename, file_path, file_size, status)
VALUES ('invoice_001.pdf', '/tmp/uploads/invoice_001.pdf', 1048576, 'processing');
```

**Rust実装**:
```rust
conn.execute(
    "INSERT INTO ocr_results (filename, file_path, file_size, status) VALUES (?1, ?2, ?3, ?4)",
    params![filename, file_path, file_size, "processing"],
)?;
```

### SELECT

**全件取得（ページネーション）**:
```sql
SELECT * FROM ocr_results
ORDER BY created_at DESC
LIMIT 10 OFFSET 0;
```

**特定IDで取得**:
```sql
SELECT * FROM ocr_results WHERE id = ?;
```

**ステータスでフィルタ**:
```sql
SELECT * FROM ocr_results
WHERE status = 'completed'
ORDER BY created_at DESC;
```

**車番で検索**:
```sql
SELECT * FROM ocr_results
WHERE vehicle_number LIKE '%品川%'
ORDER BY created_at DESC;
```

**集計クエリ**:
```sql
SELECT
    status,
    COUNT(*) as count,
    AVG(processing_time) as avg_time
FROM ocr_results
GROUP BY status;
```

**Rust実装**:
```rust
let mut stmt = conn.prepare(
    "SELECT * FROM ocr_results ORDER BY created_at DESC LIMIT ? OFFSET ?"
)?;

let results = stmt.query_map(params![limit, offset], |row| {
    Ok(OcrResult {
        id: row.get(0)?,
        filename: row.get(1)?,
        vehicle_number: row.get(4)?,
        // ...
    })
})?;
```

### UPDATE

**OCR結果を更新**:
```sql
UPDATE ocr_results
SET
    vehicle_number = ?,
    pickup_location = ?,
    delivery_location = ?,
    delivery_destination = ?,
    status = 'completed',
    processing_time = ?,
    updated_at = CURRENT_TIMESTAMP
WHERE id = ?;
```

**手動修正**:
```sql
UPDATE ocr_results
SET
    vehicle_number = ?,
    updated_at = CURRENT_TIMESTAMP
WHERE id = ?;
```

**Rust実装**:
```rust
conn.execute(
    "UPDATE ocr_results
     SET vehicle_number = ?, pickup_location = ?,
         delivery_location = ?, delivery_destination = ?,
         status = 'completed', processing_time = ?,
         updated_at = CURRENT_TIMESTAMP
     WHERE id = ?",
    params![
        vehicle_number,
        pickup_location,
        delivery_location,
        delivery_destination,
        processing_time,
        id
    ],
)?;
```

### DELETE

**レコード削除**:
```sql
DELETE FROM ocr_results WHERE id = ?;
```

**古いレコードの一括削除**:
```sql
DELETE FROM ocr_results
WHERE created_at < datetime('now', '-30 days');
```

**Rust実装**:
```rust
conn.execute("DELETE FROM ocr_results WHERE id = ?", params![id])?;
```

---

## データベース接続管理

### 接続プール（Rust）

```rust
use rusqlite::{Connection, Result};
use std::sync::{Arc, Mutex};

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

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn get_connection(&self) -> Arc<Mutex<Connection>> {
        Arc::clone(&self.conn)
    }
}
```

### トランザクション

```rust
let tx = conn.transaction()?;

tx.execute(
    "INSERT INTO ocr_results (filename, status) VALUES (?1, ?2)",
    params![filename, "processing"],
)?;

tx.execute(
    "UPDATE ocr_results SET status = 'completed' WHERE id = ?1",
    params![id],
)?;

tx.commit()?;
```

---

## パフォーマンス最適化

### 1. WALモード

```sql
PRAGMA journal_mode=WAL;
```

**メリット**:
- 読み取りと書き込みの同時実行が可能
- パフォーマンス向上（最大10倍）

### 2. インデックスの活用

```sql
-- インデックスが使用されているか確認
EXPLAIN QUERY PLAN
SELECT * FROM ocr_results WHERE vehicle_number = '品川 500 あ 1234';
```

### 3. VACUUM

```sql
-- データベースファイルの最適化
VACUUM;
```

**実行タイミング**:
- 大量削除後
- 定期的なメンテナンス（月1回など）

### 4. ANALYZE

```sql
-- 統計情報の更新
ANALYZE;
```

**実行タイミング**:
- データ量が大きく変化した後
- インデックス追加後

---

## バックアップ

### バックアップスクリプト

```bash
#!/bin/bash
# backup.sh

DB_FILE="backend-rust/ocr_results.db"
BACKUP_DIR="backups"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)

mkdir -p $BACKUP_DIR

# SQLiteバックアップ
sqlite3 $DB_FILE ".backup '$BACKUP_DIR/ocr_results_$TIMESTAMP.db'"

# 古いバックアップ削除（30日以上前）
find $BACKUP_DIR -name "ocr_results_*.db" -mtime +30 -delete

echo "Backup completed: $BACKUP_DIR/ocr_results_$TIMESTAMP.db"
```

### リストア

```bash
#!/bin/bash
# restore.sh

BACKUP_FILE=$1
DB_FILE="backend-rust/ocr_results.db"

if [ -z "$BACKUP_FILE" ]; then
    echo "Usage: ./restore.sh <backup_file>"
    exit 1
fi

# 現在のDBをバックアップ
cp $DB_FILE "${DB_FILE}.before_restore"

# リストア
cp $BACKUP_FILE $DB_FILE

echo "Restore completed from: $BACKUP_FILE"
```

---

## セキュリティ

### SQLインジェクション対策

**NG例**:
```rust
// 危険！SQLインジェクションの可能性
let query = format!("SELECT * FROM ocr_results WHERE id = {}", user_input);
conn.execute(&query, [])?;
```

**OK例**:
```rust
// プリペアドステートメント使用
conn.query_row(
    "SELECT * FROM ocr_results WHERE id = ?",
    params![user_input],
    |row| { /* ... */ }
)?;
```

### データ暗号化

```sql
-- 機密情報カラムの暗号化（将来実装）
CREATE TABLE encrypted_data (
    id INTEGER PRIMARY KEY,
    encrypted_value BLOB,
    iv BLOB,
    tag BLOB
);
```

---

## モニタリング

### テーブルサイズ確認

```sql
SELECT
    name,
    SUM(pgsize) / 1024.0 / 1024.0 AS size_mb
FROM dbstat
WHERE name = 'ocr_results'
GROUP BY name;
```

### レコード数確認

```sql
SELECT COUNT(*) FROM ocr_results;
```

### ステータス別集計

```sql
SELECT status, COUNT(*)
FROM ocr_results
GROUP BY status;
```

---

## まとめ

SQLiteを使用したシンプルで効率的なデータベース設計。
適切なインデックス配置により高速なクエリ実行を実現し、
将来的な拡張にも対応可能な構造となっている。
