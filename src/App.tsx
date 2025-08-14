function App() {
  return (
    <div className="app">
      <header>
        <h1>🌐 Veil Browser</h1>
        <VeilAddressBar />
      </header>

      <webview
        id="veil-webview"
        src="about:blank"
        style={{ width: '100%', height: 'calc(100vh - 100px)' }}
      />

      <footer>
        <AIStatus />
      </footer>
    </div>
  );
}