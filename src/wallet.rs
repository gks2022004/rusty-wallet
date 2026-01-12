// Step 5 — Wire Domain to Crypto
// Wallet delegates to crypto, never duplicates logic
// Wallet OWNS the private key

use crate::error::WalletError;
use crate::types::{KeyPair, PublicKey, Signature};

/// A wallet owns a keypair and provides high-level operations
pub struct Wallet {
    // TODO: Store KeyPair
    // The wallet OWNS the private key
}

impl Wallet {
    /// Create a new wallet with a fresh keypair
    pub fn new() -> Result<Self, WalletError> {
        // TODO: Generate keypair using crypto module
        // TODO: Return Wallet owning the keypair
        todo!()
    }

    /// Reconstruct wallet from existing key material
    /// Used when loading from storage
    pub fn from_keypair(_keypair: KeyPair) -> Self {
        // TODO: Construct wallet from existing keypair
        todo!()
    }

    /// Sign a message
    /// Wallet handles hashing internally via crypto module
    pub fn sign(&self, _message: &[u8]) -> Result<Signature, WalletError> {
        // TODO: Hash message using crypto::hash
        // TODO: Sign hash using keypair
        // TODO: Return Signature
        todo!()
    }

    /// Verify a message signature against this wallet's public key
    pub fn verify(&self, _message: &[u8], _signature: &Signature) -> Result<(), WalletError> {
        // TODO: Hash message using crypto::hash
        // TODO: Verify using public key
        todo!()
    }

    /// Get the wallet's public key
    pub fn public_key(&self) -> PublicKey {
        // TODO: Return clone of public key
        todo!()
    }

    /// Get the wallet's address (derived from public key)
    /// This is what you share with others
    pub fn address(&self) -> String {
        // TODO: Derive address from public key
        // Options: hex encode, base58, bech32, etc.
        todo!()
    }

    /// Get reference to keypair for serialization
    /// ⚠️ Be careful with this - only for storage module
    pub(crate) fn keypair(&self) -> &KeyPair {
        // TODO: Return reference to keypair
        todo!()
    }
}

// ============ Standalone Verification ============
/// Verify a signature without having the full wallet
/// Useful for verifying others' signatures
pub fn verify_with_public_key(
    _public_key: &PublicKey,
    _message: &[u8],
    _signature: &Signature,
) -> Result<(), WalletError> {
    // TODO: Hash message
    // TODO: Verify signature against public key
    todo!()
}
