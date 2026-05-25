use ed25519_dalek::{SigningKey};
use rand::rngs::OsRng;
use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct UserIdentity {
    pub alias: String,      // Local alias (never transmitted)
    pub public_key: [u8; 32],
}

impl UserIdentity {
    pub fn generate(alias: &str) -> (Self, SigningKey) {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let public_key = signing_key.verifying_key().to_bytes();
        
        (Self { alias: alias.to_string(), public_key }, signing_key)
    }

    // FORENSIC FEATURE: Returns a SHA-256 hash of the public key.
    // Even if the alias "Priyanshi" is known, the protocol only uses this.
    pub fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.public_key);
        let result = hasher.finalize();
        format!("0x{}", hex::encode(&result[..12])) // Masking the full hash
    }
}