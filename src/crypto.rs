// Step 4 — Crypto Primitives (Isolated)
// This layer must be boringly correct
// All inputs: &[u8], all outputs: fixed-size arrays

use crate::error::WalletError;

// Suggested crate: ed25519-dalek or ring

// ============ Constants ============
// pub const HASH_SIZE: usize = 32;
// pub const PUBLIC_KEY_SIZE: usize = 32;
// pub const PRIVATE_KEY_SIZE: usize = 32;
// pub const SIGNATURE_SIZE: usize = 64;

// ============ Hashing ============
/// Hash a message using SHA-256 (or your choice)
/// Returns fixed-size array
pub fn hash(_message: &[u8]) -> [u8; 32] {
    // TODO: Implement hashing
    // Hint: use sha2 crate
    todo!()
}

// ============ Key Generation ============
/// Generate a new keypair
/// Returns (private_key_bytes, public_key_bytes)
pub fn generate_keypair() -> Result<([u8; 32], [u8; 32]), WalletError> {
    // TODO: Implement keypair generation
    // Hint: use ed25519-dalek or ring
    todo!()
}

// ============ Signing ============
/// Sign a hash with a private key
/// Input: hash (not raw message!), private key bytes
/// Output: signature bytes
pub fn sign(_hash: &[u8; 32], _private_key: &[u8; 32]) -> Result<[u8; 64], WalletError> {
    // TODO: Implement signing
    todo!()
}

// ============ Verification ============
/// Verify a signature
/// Input: hash, signature bytes, public key bytes
/// Output: Ok(()) if valid, Err(InvalidSignature) if not
pub fn verify(
    _hash: &[u8; 32],
    _signature: &[u8; 64],
    _public_key: &[u8; 32],
) -> Result<(), WalletError> {
    // TODO: Implement verification
    // Return WalletError::InvalidSignature on failure
    todo!()
}

// ============ Unit Tests ============
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_deterministic() {
        // TODO: Same input → same output
    }

    #[test]
    fn test_sign_verify_roundtrip() {
        // TODO: Generate key, sign, verify should pass
    }

    #[test]
    fn test_wrong_signature_fails() {
        // TODO: Tampered signature should fail verification
    }

    #[test]
    fn test_wrong_key_fails() {
        // TODO: Different public key should fail verification
    }
}
