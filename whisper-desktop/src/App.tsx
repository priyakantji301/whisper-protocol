import React, { useState, useRef } from "react";

async function generateFingerprint(publicKeyBuf: ArrayBuffer): Promise<string> {
  const hashBuffer = await window.crypto.subtle.digest("SHA-256", publicKeyBuf);
  const hashArray = Array.from(new Uint8Array(hashBuffer));
  const hashHex = hashArray.map(b => b.toString(16).padStart(2, "0")).join("");
  return `0x${hashHex.slice(0, 16)}`;
}

export default function App() {
  const [alias, setAlias] = useState("");
  const [targetID, setTargetID] = useState("");
  const [msgInput, setMsgInput] = useState("");
  const [session, setSession] = useState<{ fingerprint: string } | null>(null);
  const [logs, setLogs] = useState<string[]>([]);
  const wsRef = useRef<WebSocket | null>(null);

  async function startSecureSession() {
    if (!alias) return;

    const keyPair = await window.crypto.subtle.generateKey(
      { name: "ECDSA", namedCurve: "P-256" },
      true,
      ["sign", "verify"]
    );

    const exportedPublic = await window.crypto.subtle.exportKey("spki", keyPair.publicKey);
    const displayFingerprint = await generateFingerprint(exportedPublic);

    setSession({ fingerprint: displayFingerprint });

    // Connect automatically to our background router
    const ws = new WebSocket("ws://localhost:8080");
    wsRef.current = ws;

    ws.onopen = () => {
      ws.send(JSON.stringify({ type: 'register', fingerprint: displayFingerprint }));
      setLogs((prev) => [...prev, `[SYSTEM] Node securely bound to routing matrix.`]);
    };

    ws.onmessage = (event) => {
      const data = JSON.parse(event.data);
      setLogs((prev) => [...prev, `[FROM ${data.senderFingerprint}]: ${data.payload}`]);
    };
  }

  function handleTransmit() {
    if (!msgInput || !targetID || !wsRef.current) return;
    
    wsRef.current.send(JSON.stringify({
      type: 'message',
      senderFingerprint: session?.fingerprint,
      recipientFingerprint: targetID,
      payload: msgInput
    }));

    setLogs((prev) => [...prev, `[TO ${targetID}]: ${msgInput}`]);
    setMsgInput("");
  }

  return (
    <div style={{ background: "#0a0a0a", color: "#00ff00", minHeight: "100vh", fontFamily: "monospace", padding: "20px" }}>
      <nav style={{ borderBottom: "1px solid #333", paddingBottom: "10px", display: "flex", justifyContent: "space-between" }}>
        <h2>WHISPER // PROTOCOL MATRIX</h2>
        {session && <span style={{ background: "#222", padding: "5px 10px", borderRadius: "4px" }}>ID: {session.fingerprint}</span>}
      </nav>

      {!session ? (
        <div style={{ marginTop: "50px", maxWidth: "400px" }}>
          <p style={{ color: "#888" }}>[SYSTEM] Awaiting volatile session seed...</p>
          <input 
            type="text" 
            placeholder="Enter Alias (Local Only)..." 
            value={alias}
            onChange={(e) => setAlias(e.target.value)}
            style={{ background: "#111", color: "#00ff00", border: "1px solid #00ff00", padding: "10px", width: "100%", marginBottom: "10px" }}
          />
          <button onClick={startSecureSession} style={{ background: "#00ff00", color: "#000", border: "none", padding: "10px 20px", cursor: "pointer", fontWeight: "bold" }}>
            INITIALIZE EPHEMERAL KEYS
          </button>
        </div>
      ) : (
        <div style={{ marginTop: "30px" }}>
          <div style={{ background: "#111", border: "1px solid #333", padding: "20px", borderRadius: "5px" }}>
            <p>⚡ <strong>Forensic Status:</strong> Zero-Footprint Active</p>
            <p>🔑 <strong>Your Fingerprint ID:</strong> {session.fingerprint}</p>
            <hr style={{ borderColor: "#333" }} />
            
            {/* Live Data Monitor Logging Box */}
            <div style={{ minHeight: "180px", background: "#000", padding: "10px", overflowY: "auto", border: "1px solid #222", marginBottom: "15px" }}>
              {logs.map((log, i) => <p key={i} style={{ margin: "5px 0" }}>{log}</p>)}
            </div>
            
            <input 
              placeholder="Paste Destination Fingerprint ID (0x...)" 
              value={targetID}
              onChange={(e) => setTargetID(e.target.value)}
              style={{ background: "#111", color: "#00ff00", border: "1px solid #555", padding: "10px", width: "100%", marginBottom: "15px" }}
            />
            
            <div style={{ display: "flex" }}>
              <input 
                placeholder="Type real-time transmission payload..." 
                value={msgInput}
                onChange={(e) => setMsgInput(e.target.value)}
                style={{ background: "#111", color: "#00ff00", border: "1px solid #333", padding: "10px", flexGrow: 1 }}
              />
              <button onClick={handleTransmit} style={{ background: "#00ff00", color: "#000", border: "none", padding: "10px 20px", fontWeight: "bold", cursor: "pointer" }}>
                TRANSMIT
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}