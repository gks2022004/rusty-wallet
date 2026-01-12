// Step 6 — Persistence Layer (Storage)
// Path: ~/.wallet/wallet.json
// Format: JSON
// Permissions: user-only (0600)
//
// ⚠️ This is where many wallets break. Be careful.
// Storage returns domain types, never performs crypto

use crate::error::WalletError;
use crate::wallet::Wallet;

use std::path::PathBuf;

// ============ Constants ============
// const WALLET_DIR: &str = ".wallet";
// const WALLET_FILE: &str = "wallet.json";
// const WALLET_VERSION: u32 = 1;

// ============ Wallet File Format ============
/// The on-disk format for wallet data
/// Version your wallet file!
#[derive(Debug)]
pub struct WalletFile {
    // TODO: version: u32
    // TODO: private_key: String (hex or base64 encoded)
    // TODO: public_key: String (hex or base64 encoded)
    // TODO: created_at: Option<String>
}

// TODO: Derive or implement Serialize, Deserialize for WalletFile

// ============ Path Helpers ============
/// Get the wallet directory path (~/.wallet)
pub fn wallet_dir() -> Result<PathBuf, WalletError> {
    // TODO: Get home directory
    // TODO: Append .wallet
    // Hint: use dirs crate or std::env::var("HOME")
    todo!()
}

/// Get the wallet file path (~/.wallet/wallet.json)
pub fn wallet_path() -> Result<PathBuf, WalletError> {
    // TODO: Get wallet_dir and append wallet.json
    todo!()
}

// ============ Core Operations ============
/// Check if a wallet already exists
pub fn wallet_exists() -> Result<bool, WalletError> {
    // TODO: Check if wallet file exists at expected path
    todo!()
}

/// Save wallet to disk
/// Creates directory if needed
/// Sets proper file permissions (user-only)
pub fn save_wallet(_wallet: &Wallet) -> Result<(), WalletError> {
    // TODO: Create wallet directory if it doesn't exist
    // TODO: Check if wallet already exists → WalletAlreadyExists
    // TODO: Serialize wallet to WalletFile format
    // TODO: Write JSON to file
    // TODO: Set file permissions to 0600 (Unix)
    // Hint: use std::os::unix::fs::PermissionsExt on Unix
    todo!()
}

/// Load wallet from disk
pub fn load_wallet() -> Result<Wallet, WalletError> {
    // TODO: Check if wallet exists → WalletNotFound
    // TODO: Read file contents
    // TODO: Deserialize JSON → WalletFile
    // TODO: Handle corruption gracefully → SerializationError
    // TODO: Convert WalletFile to domain types
    // TODO: Reconstruct Wallet
    todo!()
}

/// Delete wallet file (use with caution!)
pub fn delete_wallet() -> Result<(), WalletError> {
    // TODO: Check if wallet exists
    // TODO: Delete file
    todo!()
}

// ============ Unit Tests ============
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_save_load_roundtrip() {
        // TODO: Create wallet, save, load, verify public key matches
    }

    #[test]
    fn test_wallet_not_found() {
        // TODO: Loading non-existent wallet returns WalletNotFound
    }

    #[test]
    fn test_corrupted_file() {
        // TODO: Write invalid JSON, load should return SerializationError
    }

    #[test]
    fn test_wallet_already_exists() {
        // TODO: Save twice should return WalletAlreadyExists
    }
}
