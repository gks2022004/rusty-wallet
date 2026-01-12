// Step 3 — Domain Types (No Crypto Yet)
// These are the core concepts - just shapes, no implementation

use crate::error::WalletError;

/// The private key - NEVER expose this
/// TODO: Consider using zeroize crate to clear memory on drop
pub struct KeyPair {
    // TODO: Store private key bytes
    // Hint: [u8; 32] for ed25519
}

/// Public key - safe to share, clonable
#[derive(Clone, Debug)]
pub struct PublicKey {
    // TODO: Store public key bytes
    // Hint: [u8; 32] for ed25519
}

/// Signature - opaque bytes, no interpretation
#[derive(Debug)]
pub struct Signature {
    // TODO: Store signature bytes
    // Hint: [u8; 64] for ed25519
}

// ============ KeyPair API ============
impl KeyPair {
    // TODO: pub fn generate() -> Result<Self, WalletError>
    
    // TODO: pub fn public_key(&self) -> PublicKey
    
    // TODO: pub fn sign(&self, message: &[u8]) -> Result<Signature, WalletError>
}

// ============ PublicKey API ============
impl PublicKey {
    // TODO: pub fn as_bytes(&self) -> &[u8]
    
    // TODO: pub fn from_bytes(bytes: &[u8]) -> Result<Self, WalletError>
    
    // TODO: pub fn verify(&self, message: &[u8], signature: &Signature) -> Result<(), WalletError>
}

// ============ Signature API ============
impl Signature {
    // TODO: pub fn as_bytes(&self) -> &[u8]
    
    // TODO: pub fn from_bytes(bytes: &[u8]) -> Result<Self, WalletError>
}
