# フロントエンド仕様書

## 目次

1. [概要](#概要)
2. [画面構成](#画面構成)
3. [コンポーネント設計](#コンポーネント設計)
4. [状態管理](#状態管理)
5. [ルーティング](#ルーティング)
6. [API通信](#api通信)
7. [UI/UXガイドライン](#uiuxガイドライン)

---

## 概要

### 基本情報

- **URL**: `http://localhost:5173`
- **フレームワーク**: React 18.3+
- **言語**: TypeScript 5.4+
- **ビルドツール**: Vite 5.2+
- **スタイリング**: CSS Modules / Styled Components

### 責務

1. PDFファイルのアップロードUI提供
2. OCR処理結果の一覧表示
3. 処理結果の詳細表示・編集
4. バックエンドAPIとの通信

---

## 画面構成

### 画面一覧

| 画面名 | パス | 説明 |
|-------|------|------|
| ホーム | `/` | アップロードと一覧表示 |
| 詳細 | `/results/:id` | 処理結果詳細・編集 |

### 画面フロー

```
[ホーム画面]
    ├─ PDFアップロード
    │   ├─ ドラッグ&ドロップエリア
    │   └─ ファイル選択ボタン
    │
    ├─ 処理結果一覧
    │   ├─ テーブル表示
    │   ├─ ページネーション
    │   └─ 検索・フィルター
    │
    └─ 詳細画面へ遷移
        │
        [詳細画面]
        ├─ データ表示
        ├─ 編集フォーム
        └─ 保存/削除ボタン
```

---

## コンポーネント設計

### コンポーネント階層

```
App.tsx
├── Layout
│   ├── Header
│   └── Main
│       ├── HomePage
│       │   ├── UploadForm
│       │   │   ├── DropZone
│       │   │   └── FileInput
│       │   └── ResultList
│       │       ├── ResultTable
│       │       ├── ResultRow
│       │       └── Pagination
│       └── DetailPage
│           ├── ResultDetail
│           ├── EditForm
│           └── ActionButtons
└── Common
    ├── Button
    ├── Input
    ├── Loading
    └── ErrorMessage
```

### 主要コンポーネント

#### 1. UploadForm

**責務**: PDFファイルのアップロード

**Props**:
```typescript
interface UploadFormProps {
  onUploadSuccess: (result: OcrResult) => void;
  onUploadError: (error: string) => void;
}
```

**State**:
```typescript
interface UploadFormState {
  file: File | null;
  uploading: boolean;
  progress: number;
}
```

**実装例**:
```tsx
const UploadForm: React.FC<UploadFormProps> = ({ onUploadSuccess, onUploadError }) => {
  const [file, setFile] = useState<File | null>(null);
  const [uploading, setUploading] = useState(false);

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.files && e.target.files[0]) {
      setFile(e.target.files[0]);
    }
  };

  const handleUpload = async () => {
    if (!file) return;

    setUploading(true);
    try {
      const result = await uploadFile(file);
      onUploadSuccess(result);
    } catch (error) {
      onUploadError(error.message);
    } finally {
      setUploading(false);
    }
  };

  return (
    <div className="upload-form">
      <DropZone onFileSelect={setFile} />
      <input type="file" accept=".pdf" onChange={handleFileChange} />
      <button onClick={handleUpload} disabled={!file || uploading}>
        {uploading ? '処理中...' : 'アップロード'}
      </button>
    </div>
  );
};
```

#### 2. ResultList

**責務**: OCR処理結果の一覧表示

**Props**:
```typescript
interface ResultListProps {
  results: OcrResult[];
  loading: boolean;
  onSelectResult: (id: number) => void;
  onDeleteResult: (id: number) => void;
}
```

**実装例**:
```tsx
const ResultList: React.FC<ResultListProps> = ({
  results,
  loading,
  onSelectResult,
  onDeleteResult
}) => {
  if (loading) {
    return <Loading />;
  }

  return (
    <div className="result-list">
      <table>
        <thead>
          <tr>
            <th>ID</th>
            <th>ファイル名</th>
            <th>車番</th>
            <th>引き取り場所</th>
            <th>搬入先</th>
            <th>作成日時</th>
            <th>操作</th>
          </tr>
        </thead>
        <tbody>
          {results.map((result) => (
            <ResultRow
              key={result.id}
              result={result}
              onSelect={onSelectResult}
              onDelete={onDeleteResult}
            />
          ))}
        </tbody>
      </table>
    </div>
  );
};
```

#### 3. ResultDetail

**責務**: 処理結果の詳細表示・編集

**Props**:
```typescript
interface ResultDetailProps {
  resultId: number;
}
```

**State**:
```typescript
interface ResultDetailState {
  result: OcrResult | null;
  editing: boolean;
  loading: boolean;
}
```

**実装例**:
```tsx
const ResultDetail: React.FC<ResultDetailProps> = ({ resultId }) => {
  const [result, setResult] = useState<OcrResult | null>(null);
  const [editing, setEditing] = useState(false);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    fetchResult(resultId).then((data) => {
      setResult(data);
      setLoading(false);
    });
  }, [resultId]);

  const handleSave = async (updatedResult: OcrResult) => {
    await updateResult(resultId, updatedResult);
    setResult(updatedResult);
    setEditing(false);
  };

  if (loading) {
    return <Loading />;
  }

  return (
    <div className="result-detail">
      {editing ? (
        <EditForm result={result} onSave={handleSave} onCancel={() => setEditing(false)} />
      ) : (
        <>
          <ResultDisplay result={result} />
          <button onClick={() => setEditing(true)}>編集</button>
        </>
      )}
    </div>
  );
};
```

---

## 状態管理

### グローバル状態

```typescript
interface AppState {
  results: OcrResult[];
  loading: boolean;
  error: string | null;
  currentPage: number;
  totalPages: number;
}
```

### 状態管理方法

**Phase 1 (MVP)**: React Context API
```typescript
const AppContext = createContext<AppState | null>(null);

export const AppProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [state, setState] = useState<AppState>(initialState);

  return (
    <AppContext.Provider value={{ state, setState }}>
      {children}
    </AppContext.Provider>
  );
};
```

**Phase 2 (将来)**: Zustand / Redux Toolkit

---

## ルーティング

### ルート定義

```typescript
import { BrowserRouter, Routes, Route } from 'react-router-dom';

function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<HomePage />} />
        <Route path="/results/:id" element={<DetailPage />} />
      </Routes>
    </BrowserRouter>
  );
}
```

---

## API通信

### API Client

```typescript
// src/api/client.ts
import axios from 'axios';

const apiClient = axios.create({
  baseURL: 'http://localhost:8000',
  timeout: 30000,
  headers: {
    'Content-Type': 'application/json',
  },
});

export default apiClient;
```

### API関数

```typescript
// src/api/ocr.ts
import apiClient from './client';

export interface OcrResult {
  id: number;
  filename: string;
  vehicle_number: string | null;
  pickup_location: string | null;
  delivery_location: string | null;
  delivery_destination: string | null;
  status: string;
  created_at: string;
  updated_at: string;
}

export const uploadFile = async (file: File): Promise<OcrResult> => {
  const formData = new FormData();
  formData.append('file', file);

  const response = await apiClient.post<OcrResult>('/api/upload', formData, {
    headers: {
      'Content-Type': 'multipart/form-data',
    },
  });

  return response.data;
};

export const getResults = async (limit = 10, offset = 0): Promise<OcrResult[]> => {
  const response = await apiClient.get<{ results: OcrResult[] }>(
    `/api/results?limit=${limit}&offset=${offset}`
  );

  return response.data.results;
};

export const getResultById = async (id: number): Promise<OcrResult> => {
  const response = await apiClient.get<OcrResult>(`/api/results/${id}`);
  return response.data;
};

export const updateResult = async (
  id: number,
  data: Partial<OcrResult>
): Promise<OcrResult> => {
  const response = await apiClient.put<OcrResult>(`/api/results/${id}`, data);
  return response.data;
};

export const deleteResult = async (id: number): Promise<void> => {
  await apiClient.delete(`/api/results/${id}`);
};
```

### エラーハンドリング

```typescript
import { AxiosError } from 'axios';

apiClient.interceptors.response.use(
  (response) => response,
  (error: AxiosError) => {
    if (error.response) {
      // サーバーエラー
      console.error('Server error:', error.response.data);
    } else if (error.request) {
      // ネットワークエラー
      console.error('Network error:', error.request);
    } else {
      // その他のエラー
      console.error('Error:', error.message);
    }
    return Promise.reject(error);
  }
);
```

---

## UI/UXガイドライン

### デザインシステム

#### カラーパレット

```css
:root {
  --primary-color: #646cff;
  --secondary-color: #535bf2;
  --background-color: #242424;
  --surface-color: #1a1a1a;
  --text-color: rgba(255, 255, 255, 0.87);
  --text-secondary: rgba(255, 255, 255, 0.6);
  --border-color: rgba(255, 255, 255, 0.1);
  --error-color: #ff4444;
  --success-color: #00c851;
}
```

#### タイポグラフィ

```css
body {
  font-family: Inter, system-ui, Avenir, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.5;
}

h1 { font-size: 2rem; font-weight: 700; }
h2 { font-size: 1.5rem; font-weight: 600; }
h3 { font-size: 1.25rem; font-weight: 600; }
```

#### スペーシング

```css
.spacing-xs { padding: 0.25rem; }
.spacing-sm { padding: 0.5rem; }
.spacing-md { padding: 1rem; }
.spacing-lg { padding: 1.5rem; }
.spacing-xl { padding: 2rem; }
```

### アクセシビリティ

- **キーボードナビゲーション**: Tab, Enter, Escapeでの操作
- **スクリーンリーダー対応**: aria-label, aria-describedby
- **色のコントラスト**: WCAG AA準拠（最小4.5:1）
- **フォーカス表示**: 明確なフォーカスインジケーター

### レスポンシブデザイン

```css
/* モバイル */
@media (max-width: 768px) {
  .result-table {
    display: block;
    overflow-x: auto;
  }
}

/* タブレット */
@media (min-width: 769px) and (max-width: 1024px) {
  .container {
    max-width: 960px;
  }
}

/* デスクトップ */
@media (min-width: 1025px) {
  .container {
    max-width: 1280px;
  }
}
```

### ローディング状態

```tsx
const Loading: React.FC = () => (
  <div className="loading">
    <div className="spinner" />
    <p>処理中...</p>
  </div>
);
```

### エラー表示

```tsx
const ErrorMessage: React.FC<{ message: string }> = ({ message }) => (
  <div className="error-message">
    <span className="error-icon">⚠️</span>
    <p>{message}</p>
  </div>
);
```

---

## パフォーマンス最適化

### 1. コード分割

```typescript
import { lazy, Suspense } from 'react';

const DetailPage = lazy(() => import('./pages/DetailPage'));

function App() {
  return (
    <Suspense fallback={<Loading />}>
      <DetailPage />
    </Suspense>
  );
}
```

### 2. メモ化

```typescript
import { memo, useMemo } from 'react';

const ResultRow = memo<ResultRowProps>(({ result }) => {
  // コンポーネント実装
});

const filteredResults = useMemo(() => {
  return results.filter((r) => r.vehicle_number?.includes(searchTerm));
}, [results, searchTerm]);
```

### 3. 仮想化

```typescript
import { FixedSizeList } from 'react-window';

<FixedSizeList
  height={600}
  itemCount={results.length}
  itemSize={50}
  width="100%"
>
  {({ index, style }) => (
    <div style={style}>
      <ResultRow result={results[index]} />
    </div>
  )}
</FixedSizeList>
```

---

## テスト

### ユニットテスト

```typescript
import { render, screen, fireEvent } from '@testing-library/react';
import { UploadForm } from './UploadForm';

describe('UploadForm', () => {
  it('ファイル選択後にアップロードボタンが有効になる', () => {
    render(<UploadForm onUploadSuccess={() => {}} onUploadError={() => {}} />);

    const input = screen.getByRole('button', { name: /アップロード/ });
    expect(input).toBeDisabled();

    // ファイル選択をシミュレート
    const file = new File(['content'], 'test.pdf', { type: 'application/pdf' });
    const fileInput = screen.getByRole('input', { type: 'file' });
    fireEvent.change(fileInput, { target: { files: [file] } });

    expect(input).not.toBeDisabled();
  });
});
```

---

## まとめ

フロントエンドはReact + TypeScriptで実装し、直感的なUIと高いパフォーマンスを提供する。
コンポーネント設計により再利用性と保守性を確保し、段階的な機能追加が可能な構造となっている。
