// Rusty Wallet - A simple cryptocurrency wallet
// 
// Architecture:
// ┌─────────────────────────────────────────────────────────┐
// │                        CLI                              │
// │                   (argument parsing)                    │
// └────────────────────────┬────────────────────────────────┘
//                          │
// ┌────────────────────────▼────────────────────────────────┐
// │                     Commands                            │
// │              (intent logic, orchestration)              │
// └────────────────────────┬────────────────────────────────┘
//                          │
//          ┌───────────────┼───────────────┐
//          │               │               │
// ┌────────▼───────┐ ┌─────▼─────┐ ┌───────▼───────┐
// │    Wallet      │ │  Storage  │ │    Types      │
// │ (domain logic) │ │ (persist) │ │ (core shapes) │
// └────────┬───────┘ └───────────┘ └───────────────┘
//          │
// ┌────────▼───────┐
// │    Crypto      │
// │ (primitives)   │
// └────────────────┘
//
// Error handling flows up through WalletError

mod cli;
mod commands;
mod crypto;
mod error;
mod storage;
mod types;
mod wallet;

use std::process;

fn main() {
    // TODO: Call cli::run()
    // TODO: Handle errors gracefully
    // TODO: Exit with appropriate code
    
    // Example:
    // if let Err(e) = cli::run() {
    //     eprintln!("Error: {}", cli::format_error(&e));
    //     process::exit(1);
    // }
    
    println!("Rusty Wallet - Implementation pending!");
    println!();
    println!("Start implementing in this order:");
    println!("  1. error.rs   - Error types (Display, Error traits)");
    println!("  2. types.rs   - Domain types (KeyPair, PublicKey, Signature)");
    println!("  3. crypto.rs  - Crypto primitives (hash, sign, verify)");
    println!("  4. wallet.rs  - Wallet logic (connects types + crypto)");
    println!("  5. storage.rs - Persistence (save/load wallet)");
    println!("  6. commands.rs - Command handlers (create, sign, verify)");
    println!("  7. cli.rs     - CLI parsing (clap)");
    println!("  8. main.rs    - Wire it all together");
}
