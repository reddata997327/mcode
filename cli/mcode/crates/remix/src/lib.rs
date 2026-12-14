//! mcode-remix — the remix-rust toolset as a native mcode crate.
//!
//! Pure-Rust Ethereum primitives and mainnet client: RLP/keccak, legacy and
//! typed (EIP-2930/1559) transactions, secp256k1 signing, JSON-RPC, gas
//! pricing. The `remix` binary in this package exposes the command-line tools.
//!
//! Verified upstream: `remix-rust` 0.9.0 (117 tests). Nothing here is a stub.

pub mod core;
pub mod gasfee;
pub mod rpc;
pub mod signer;
pub mod tx;

pub use core::{bytes_to_hex, hex_to_bytes, keccak256, Rlp};
pub use gasfee::Priority;
pub use rpc::EthClient;
pub use signer::Wallet;
pub use tx::{Eip1559Tx, LegacyTx, Transaction, TxKind};

/// Public Ethereum mainnet JSON-RPC endpoints, tried in order.
pub const MAINNET_ENDPOINTS: &[&str] = &[
    "https://ethereum-rpc.publicnode.com",
    "https://cloudflare-eth.com",
    "https://1rpc.io/eth",
    "https://eth.drpc.org",
    "https://rpc.flashbots.net",
    "https://eth-mainnet.public.blastapi.io",
    "https://ethereum.blockpi.network/v1/rpc/public",
    "https://rpc.ankr.com/eth",
];

/// Connects to an explicit endpoint, or probes [`MAINNET_ENDPOINTS`] and returns the first that answers.
pub fn connect_to(endpoint: Option<&str>) -> Result<EthClient, String> {
    if let Some(url) = endpoint {
        let client = EthClient::new(url);
        client.chain_id().map_err(|e| format!("{url}: {e}"))?;
        return Ok(client);
    }
    for endpoint in MAINNET_ENDPOINTS {
        let client = EthClient::new(*endpoint);
        if client.chain_id().is_ok() {
            return Ok(client);
        }
    }
    Err("no reachable mainnet endpoint (set RRX_RPC or --rpc)".into())
}

/// [`connect_to`] with the built-in endpoint list and the `RRX_RPC` override.
pub fn connect() -> Result<EthClient, String> {
    let env = std::env::var("RRX_RPC").ok();
    connect_to(env.as_deref())
}
