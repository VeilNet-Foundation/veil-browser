function DecoyModeScreen() {
  return (
    <div className="decoy">
      <h2>BitTorrent Client</h2>
      <p>Downloading: ubuntu-24.04.iso</p>
      <progress value="70" max="100" />
      <p>Peers: 127 | Speed: 2.1 MB/s</p>
    </div>
  );
}