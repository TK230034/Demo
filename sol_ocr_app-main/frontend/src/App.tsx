import { useEffect, useState } from 'react';
import { BrowserRouter, Routes, Route, Link } from 'react-router-dom';

import { UploadForm } from './components/UploadForm';
import { ResultList } from './components/ResultList';
import { Pagination } from './components/Pagination';
import { DetailPage } from './pages/DetailPage';
import { getResults, deleteResult, OcrResult } from './api/ocr';

function HomePage() {
  const [results, setResults] = useState<OcrResult[]>([]);
  const [loading, setLoading] = useState(false);
  const [total, setTotal] = useState(0);
  const [currentPage, setCurrentPage] = useState(1);
  const limit = 10;

  // データ取得
  const fetchResults = async (page: number = 1) => {
    setLoading(true);
    try {
      const offset = (page - 1) * limit;
      const response = await getResults(limit, offset);
      setResults(response.results);
      setTotal(response.total);
    } catch (error) {
      console.error('Failed to fetch results:', error);
    } finally {
      setLoading(false);
    }
  };

  // 初回ロード
  useEffect(() => {
    fetchResults(currentPage);
  }, [currentPage]);

  // アップロード完了時のコールバック
  const handleUploadSuccess = (result: OcrResult) => {
    // リストの先頭に追加
    setResults((prev) => [result, ...prev.slice(0, limit - 1)]);
    setTotal((prev) => prev + 1);
  };

  // 削除時のコールバック
  const handleDelete = async (id: number) => {
    if (!window.confirm('削除してもよろしいですか？')) return;

    try {
      await deleteResult(id);
      setResults((prev) => prev.filter((r) => r.id !== id));
      setTotal((prev) => prev - 1);
    } catch (error) {
      console.error('Failed to delete result:', error);
      alert('削除に失敗しました');
    }
  };

  // ページ変更
  const handlePageChange = (page: number) => {
    setCurrentPage(page);
  };

  const totalPages = Math.ceil(total / limit);

  return (
    <>
      <section>
        <UploadForm onUploadSuccess={handleUploadSuccess} />
      </section>

      <section>
        {loading && <p className="loading-text">読み込み中...</p>}
        <ResultList results={results} onDelete={handleDelete} />
        <Pagination
          currentPage={currentPage}
          totalPages={totalPages}
          onPageChange={handlePageChange}
        />
      </section>
    </>
  );
}

function App() {
  return (
    <BrowserRouter>
      <div className="container">
        <header>
          <Link to="/" className="header-link">
            <h1>SOL OCR App</h1>
          </Link>
          <p>Local LLM Powered OCR for Delivery Slips</p>
        </header>

        <main>
          <Routes>
            <Route path="/" element={<HomePage />} />
            <Route path="/results/:id" element={<DetailPage />} />
          </Routes>
        </main>
      </div>
    </BrowserRouter>
  );
}

export default App;
