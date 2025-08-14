import { invoke } from '@tauri-apps/api/tauri';
import { useState } from 'react';

function VeilAddressBar() {
  const [url, setUrl] = useState('');
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    try {
      const resolved = await invoke<string>('open_veil_url', { url });
      // Открываем в WebView
      const webview = document.getElementById('veil-webview') as any;
      webview.src = resolved;
    } catch (error) {
      alert(`Ошибка: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="address-bar">
      <input
        type="text"
        value={url}
        onChange={(e) => setUrl(e.target.value)}
        placeholder="Введите .veil адрес (например, chat.veil)"
      />
      <button type="submit" disabled={loading}>
        {loading ? 'Подключение...' : 'Перейти'}
      </button>
    </form>
  );
}