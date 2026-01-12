// Step 7 — Command Layer (Intent Logic)
// Commands don't know file formats
// Commands don't parse CLI args
// Commands handle errors gracefully

use crate::error::WalletError;

// ============ Command Results ============
/// Result of the create command
pub struct CreateResult {
    pub address: String,
    // TODO: Add any other info to display
}

/// Result of the address command
pub struct AddressResult {
    pub address: String,
}

/// Result of the sign command
pub struct SignResult {
    pub signature: String, // hex or base64 encoded
}

/// Result of the verify command
pub struct VerifyResult {
    pub valid: bool,
}

// ============ Commands ============
/// Create a new wallet
/// Fails if wallet already exists
pub fn create() -> Result<CreateResult, WalletError> {
    // TODO: Check if wallet exists → WalletAlreadyExists
    // TODO: Create new wallet
    // TODO: Save wallet to storage
    // TODO: Return address
    todo!()
}

/// Get the address of the current wallet
pub fn address() -> Result<AddressResult, WalletError> {
    // TODO: Load wallet from storage
    // TODO: Return address
    todo!()
}

/// Sign a message with the wallet
pub fn sign(_message: &str) -> Result<SignResult, WalletError> {
    // TODO: Load wallet from storage
    // TODO: Sign message bytes
    // TODO: Encode signature as hex/base64
    // TODO: Return encoded signature
    todo!()
}

/// Verify a signature
/// Can verify against own wallet or a provided public key
pub fn verify(
    _message: &str,
    _signature: &str,
    _public_key: Option<&str>,
) -> Result<VerifyResult, WalletError> {
    // TODO: Decode signature from hex/base64
    // TODO: If public_key provided, use it; otherwise load wallet
    // TODO: Verify signature
    // TODO: Return result (don't error on invalid sig, just return valid=false)
    todo!()
}

// ============ Optional Commands ============

/// Export public key (safe to share)
pub fn export_public_key() -> Result<String, WalletError> {
    // TODO: Load wallet
    // TODO: Return encoded public key
    todo!()
}
