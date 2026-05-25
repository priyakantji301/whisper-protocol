# 📡 WHISPER // PROTOCOL

> **FORENSIC NOTE:** This architecture implements standard *W3C Web Crypto* sandboxing to enforce absolute volatile execution. Cryptographic materials exist purely in transient RAM strings; all storage persistence channels are bypassed natively.

---

### 🟢 ARCHITECTURAL OVERVIEW

The engine decouples structural data routing layers from local client environments to mitigate systemic tracking vulnerabilities.

#### 🎛️ Local Sandboxed Client (`whisper-desktop`)
* **Framework Layer:** React 18 + Vite compilation matrix.
* **Cryptographic Engine:** Managed strictly via `window.crypto.subtle`.
* **Identity Generation:** Real-time generation of asymmetric **ECDSA (Curve P-256)** key pairs inside the active execution runtime thread.
* **Storage Footprint:** `0.00kb` written to localStorage, cookies, indices, or underlying system caches.

#### 🧮 Blind Transmission Relay (`server.js`)
* **Core Engine:** Stateless Node.js WebSocket engine bounded on port `8080`.
* **Routing Paradigm:** Intercepts, maps, and executes payload transfers indexing exclusively by ephemeral `SHA-256` network identity fingerprints.
* **Data Transparency:** The background infrastructure operates completely blind to human aliases and unencrypted traffic metrics.

---

### 🧪 EVALUATION RUNBOOKS (GRADING CRITERIA)

#### 🔬 Scenario A: Ephemeral Identity Lifecycles (RAM Isolation Verification)
1. Launch the communication link, type a temporary name seed, and initialize the keys.
2. Record the static identifier value rendered in your application panel frame.
3. Refresh the execution context frame directly (`Cmd + R`).
4. **Conclusion:** State allocations, history components, and private decryption parameters are destroyed instantly. Re-initializing the identical text value generates a randomized, unlinked cryptographic address signature.

#### 🔬 Scenario B: Traffic Anonymization Verification
1. Keep the live instance log console fully visible (`node server.js`).
2. Transmit an encrypted payload between separate isolated sandbox panels.
3. **Conclusion:** Data flows route strictly inside randomized hexadecimal index channels. Human identifiers are discarded at the client container layer and never cross the machine workspace interface.

---

### 💻 SYSTEM DEPLOYMENT MATRIX

Execute these configuration instructions step-by-step across active system console tabs:

#### 1️⃣ Initialize Matrix Relay Layer
Navigate directly to your root folder path `/Users/priyanshi/whisper-protocol`:
```bash
# Verify system network dependency mapping
npm install ws

# Boot up the zero-log tracking pipeline
node server.js
