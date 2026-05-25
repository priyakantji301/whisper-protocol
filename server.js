// whisper-protocol/server.js
const { WebSocketServer } = require('ws');

const wss = new WebSocketServer({ port: 8080 });
console.log("⚡ WHISPER RELAY ONLINE // Listening on port 8080...");

// Track active cryptographic nodes in volatile system RAM
const activeNodes = new Map();

wss.on('connection', (ws) => {
  ws.on('message', (message) => {
    try {
      const data = JSON.parse(message);
      
      // Handle initial node registration
      if (data.type === 'register') {
        activeNodes.set(data.fingerprint, ws);
        console.log(`[REGISTRY] Bound session node: ${data.fingerprint}`);
      }
      
      // Secure anonymous traffic routing via fingerprints
      if (data.type === 'message') {
        const targetSocket = activeNodes.get(data.recipientFingerprint);
        if (targetSocket) {
          targetSocket.send(JSON.stringify({
            senderFingerprint: data.senderFingerprint,
            payload: data.payload
          }));
          console.log(`[TRAFFIC] Routed payload to target destination.`);
        }
      }
    } catch (err) {
      console.error("[ERROR] Failed to parse ephemeral payload segment.");
    }
  });

  ws.on('close', () => {
    // Volatile cleanup on disconnection
    for (let [fingerprint, socket] of activeNodes.entries()) {
      if (socket === ws) {
        activeNodes.delete(fingerprint);
        console.log(`[CLEANUP] Purged node metadata: ${fingerprint}`);
      }
    }
  });
});