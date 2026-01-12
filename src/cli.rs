// Step 8 — CLI Layer (Last)
// No business logic here
// Just call command functions
// Friendly error messages
//
// CLI is replaceable, domain is not.

use crate::commands;
use crate::error::WalletError;

// Suggested crate: clap (with derive feature)

// ============ CLI Structure ============
/// Define your CLI structure here
/// Hint: Use clap's derive macros
/// 
/// Example structure:
/// ```ignore
/// #[derive(Parser)]
/// #[command(name = "rusty-wallet")]
/// #[command(about = "A simple cryptocurrency wallet")]
/// pub struct Cli {
///     #[command(subcommand)]
///     pub command: Commands,
/// }
/// 
/// #[derive(Subcommand)]
/// pub enum Commands {
///     /// Create a new wallet
///     Create,
///     /// Show wallet address
///     Address,
///     /// Sign a message
///     Sign {
///         /// Message to sign
///         message: String,
///     },
///     /// Verify a signature
///     Verify {
///         /// Message that was signed
///         message: String,
///         /// Signature to verify (hex)
///         signature: String,
///         /// Public key to verify against (optional, uses own wallet if omitted)
///         #[arg(short, long)]
///         public_key: Option<String>,
///     },
/// }
/// ```

// TODO: Define Cli struct with clap derive

// TODO: Define Commands enum

// ============ Entry Point ============
/// Parse CLI args and run the appropriate command
pub fn run() -> Result<(), WalletError> {
    // TODO: Parse CLI arguments
    // TODO: Match on command
    // TODO: Call appropriate command function
    // TODO: Print results
    // TODO: Handle errors with friendly messages
    todo!()
}

// ============ Output Formatting ============
/// Format and print successful create result
fn print_create_success(_result: &commands::CreateResult) {
    // TODO: Print wallet created message with address
    // Example: "✓ Wallet created! Address: 0x..."
}

/// Format and print address
fn print_address(_result: &commands::AddressResult) {
    // TODO: Print address
}

/// Format and print signature
fn print_signature(_result: &commands::SignResult) {
    // TODO: Print signature
}

/// Format and print verification result
fn print_verify(_result: &commands::VerifyResult) {
    // TODO: Print "✓ Valid signature" or "✗ Invalid signature"
}

// ============ Error Formatting ============
/// Convert WalletError to user-friendly message
pub fn format_error(error: &WalletError) -> String {
    match error {
        WalletError::Io(_) => {
            "File system error. Check permissions.".to_string()
        }
        WalletError::WalletAlreadyExists => {
            "A wallet already exists. Delete it first if you want to create a new one.".to_string()
        }
        WalletError::WalletNotFound => {
            "No wallet found. Create one first with: rusty-wallet create".to_string()
        }
        WalletError::InvalidSignature => {
            "Invalid signature.".to_string()
        }
        WalletError::SerializationError(_) => {
            "Wallet file is corrupted.".to_string()
        }
        WalletError::CryptoError(_) => {
            "Cryptographic operation failed.".to_string()
        }
    }
}
