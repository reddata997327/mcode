//! rr-rpc — JSON-RPC client for REAL Ethereum networks.
//!
//! This is the transport used by every on-chain tool in remix-rust.
//! There is deliberately no local simulator: everything talks to a live
//! node over HTTP (mainnet, L2s, testnets, or your own node).
//!
//! Covered methods:
//! eth_chainId, eth_blockNumber, eth_getBalance, eth_getTransactionCount,
//! eth_getCode, eth_getStorageAt, eth_call, eth_estimateGas, eth_gasPrice,
//! eth_maxPriorityFeePerGas, eth_feeHistory, eth_sendRawTransaction,
//! eth_getTransactionReceipt, eth_getTransaction, eth_getBlockByNumber,
//! debug_traceTransaction, net_version, web3_clientVersion.

use primitive_types::{H160, H256, U256};
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use thiserror::Error;

use crate::core::{hex_to_bytes, parse_h256, CoreError};

#[derive(Error, Debug)]
pub enum RpcError {
    #[error("network error: {0}")]
    Http(String),
    #[error("json-rpc error {code}: {message}")]
    JsonRpc { code: i64, message: String },
    #[error("response parse error: {0}")]
    Parse(String),
    #[error("core: {0}")]
    Core(#[from] CoreError),
}

pub type Result<T> = std::result::Result<T, RpcError>;

// ---------------------------------------------------------------------------
// quantity / data helpers
// ---------------------------------------------------------------------------

pub fn parse_quantity(v: &Value) -> Result<u128> {
    let s = v
        .as_str()
        .ok_or_else(|| RpcError::Parse(format!("expected hex quantity, got {v}")))?;
    let t = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .ok_or_else(|| RpcError::Parse(format!("not a 0x quantity: {s}")))?;
    if t.is_empty() {
        return Err(RpcError::Parse(format!("empty quantity: {s}")));
    }
    u128::from_str_radix(t, 16).map_err(|e| RpcError::Parse(format!("bad quantity {s}: {e}")))
}

pub fn parse_quantity_u64(v: &Value) -> Result<u64> {
    let q = parse_quantity(v)?;
    u64::try_from(q).map_err(|_| RpcError::Parse("quantity exceeds u64".into()))
}

pub fn parse_u256(v: &Value) -> Result<U256> {
    let s = v
        .as_str()
        .ok_or_else(|| RpcError::Parse(format!("expected hex u256, got {v}")))?;
    let t = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .ok_or_else(|| RpcError::Parse(format!("not a 0x number: {s}")))?;
    U256::from_str_radix(t, 16).map_err(|e| RpcError::Parse(format!("bad number {s}: {e}")))
}

pub fn parse_data(v: &Value) -> Result<Vec<u8>> {
    let s = v
        .as_str()
        .ok_or_else(|| RpcError::Parse(format!("expected 0x data, got {v}")))?;
    Ok(hex_to_bytes(s)?)
}

pub fn hex_quantity(n: u128) -> String {
    format!("0x{n:x}")
}

pub fn hex_quantity_u256(v: &U256) -> String {
    format!("0x{v:x}")
}

pub fn hex_data(b: &[u8]) -> String {
    format!("0x{}", crate::core::bytes_to_hex(b))
}

pub fn addr_str(a: &H160) -> String {
    format!("0x{}", hex::encode(a.0))
}

pub fn hash_str(h: &H256) -> String {
    format!("0x{}", hex::encode(h.0))
}

// ---------------------------------------------------------------------------
// request / response model types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockTag {
    Number(u64),
    Latest,
    Safe,
    Finalized,
    Pending,
    Earliest,
}

impl BlockTag {
    pub fn as_param(&self) -> Value {
        match self {
            BlockTag::Number(n) => json!(hex_quantity(*n as u128)),
            BlockTag::Latest => json!("latest"),
            BlockTag::Safe => json!("safe"),
            BlockTag::Finalized => json!("finalized"),
            BlockTag::Pending => json!("pending"),
            BlockTag::Earliest => json!("earliest"),
        }
    }
}

/// Transaction-object shape accepted by eth_call / eth_estimateGas.
#[derive(Debug, Clone, Default)]
pub struct CallTx {
    pub from: Option<H160>,
    pub to: Option<H160>,
    pub gas: Option<u64>,
    pub gas_price: Option<u128>,
    pub max_fee_per_gas: Option<u128>,
    pub max_priority_fee_per_gas: Option<u128>,
    pub value: Option<U256>,
    pub data: Vec<u8>,
}

impl CallTx {
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        if let Some(f) = self.from {
            m.insert("from".into(), json!(addr_str(&f)));
        }
        if let Some(t) = self.to {
            m.insert("to".into(), json!(addr_str(&t)));
        }
        if let Some(g) = self.gas {
            m.insert("gas".into(), json!(hex_quantity(g as u128)));
        }
        if let Some(g) = self.gas_price {
            m.insert("gasPrice".into(), json!(hex_quantity(g)));
        }
        if let Some(g) = self.max_fee_per_gas {
            m.insert("maxFeePerGas".into(), json!(hex_quantity(g)));
        }
        if let Some(g) = self.max_priority_fee_per_gas {
            m.insert("maxPriorityFeePerGas".into(), json!(hex_quantity(g)));
        }
        if let Some(v) = self.value {
            m.insert("value".into(), json!(hex_quantity_u256(&v)));
        }
        m.insert("data".into(), json!(hex_data(&self.data)));
        Value::Object(m)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FeeHistory {
    pub oldest_block: u64,
    pub base_fee_per_gas: Vec<u128>,
    pub gas_used_ratio: Vec<f64>,
    pub reward: Vec<Vec<u128>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Log {
    pub address: H160,
    pub topics: Vec<H256>,
    pub data: Vec<u8>,
    pub block_number: u64,
    pub transaction_hash: H256,
    pub log_index: Option<u64>,
    pub removed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TransactionReceipt {
    pub status: Option<bool>,
    pub transaction_hash: H256,
    pub block_number: u64,
    pub from: H160,
    pub to: Option<H160>,
    pub contract_address: Option<H160>,
    pub gas_used: u128,
    pub effective_gas_price: Option<u128>,
    pub cumulative_gas_used: Option<u128>,
    pub logs: Vec<Log>,
    pub tx_type: Option<u8>,
}

impl TransactionReceipt {
    pub fn succeeded(&self) -> bool {
        self.status.unwrap_or(false)
    }
    /// Total fee paid for this transaction, in wei (real network data).
    pub fn fee_wei(&self) -> u128 {
        self.gas_used * self.effective_gas_price.unwrap_or(0)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Block {
    pub number: u64,
    pub hash: Option<H256>,
    pub parent_hash: Option<H256>,
    pub timestamp: u64,
    pub gas_used: u128,
    pub gas_limit: u128,
    pub base_fee_per_gas: Option<u128>,
    pub transactions: Vec<H256>,
    pub miner: Option<H160>,
}

// ---------------------------------------------------------------------------
// client
// ---------------------------------------------------------------------------

pub struct EthClient {
    agent: ureq::Agent,
    endpoint: String,
    next_id: AtomicU64,
}

impl EthClient {
    pub fn new(endpoint: impl Into<String>) -> EthClient {
        EthClient {
            agent: ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(120))
                .build(),
            endpoint: endpoint.into(),
            next_id: AtomicU64::new(1),
        }
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    fn rpc(&self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let body = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params});
        let resp = match self.agent.post(&self.endpoint).send_json(body) {
            Ok(r) => r,
            Err(ureq::Error::Status(code, r)) => {
                let text = r.into_string().unwrap_or_default();
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    if let Some(err) = v.get("error") {
                        return Err(RpcError::JsonRpc {
                            code: err.get("code").and_then(|c| c.as_i64()).unwrap_or(-1),
                            message: err
                                .get("message")
                                .and_then(|m| m.as_str())
                                .unwrap_or("unknown")
                                .to_string(),
                        });
                    }
                }
                return Err(RpcError::Http(format!("http {code}: {text}")));
            }
            Err(e) => return Err(RpcError::Http(e.to_string())),
        };
        let v: Value = resp
            .into_json()
            .map_err(|e| RpcError::Parse(e.to_string()))?;
        if let Some(err) = v.get("error") {
            return Err(RpcError::JsonRpc {
                code: err.get("code").and_then(|c| c.as_i64()).unwrap_or(-1),
                message: err
                    .get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("unknown")
                    .to_string(),
            });
        }
        Ok(v.get("result").cloned().unwrap_or(Value::Null))
    }

    /// Escape hatch: call any RPC method directly (e.g. custom/debug methods).
    pub fn raw_call(&self, method: &str, params: Value) -> Result<Value> {
        self.rpc(method, params)
    }

    // -- chain / node info ---------------------------------------------------

    pub fn chain_id(&self) -> Result<u64> {
        parse_quantity_u64(&self.rpc("eth_chainId", json!([]))?)
    }

    pub fn block_number(&self) -> Result<u64> {
        parse_quantity_u64(&self.rpc("eth_blockNumber", json!([]))?)
    }

    pub fn net_version(&self) -> Result<String> {
        self.rpc("net_version", json!([]))?
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| RpcError::Parse("net_version: expected string".into()))
    }

    pub fn client_version(&self) -> Result<String> {
        self.rpc("web3_clientVersion", json!([]))?
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| RpcError::Parse("clientVersion: expected string".into()))
    }

    pub fn is_eip1559_supported(&self) -> bool {
        self.get_block(BlockTag::Latest)
            .ok()
            .flatten()
            .and_then(|b| b.base_fee_per_gas)
            .is_some()
    }

    // -- account / state -----------------------------------------------------

    pub fn get_balance(&self, address: &H160, tag: BlockTag) -> Result<U256> {
        parse_u256(&self.rpc("eth_getBalance", json!([addr_str(address), tag.as_param()]))?)
    }

    pub fn get_transaction_count(&self, address: &H160, tag: BlockTag) -> Result<u64> {
        parse_quantity_u64(&self.rpc(
            "eth_getTransactionCount",
            json!([addr_str(address), tag.as_param()]),
        )?)
    }

    pub fn get_code(&self, address: &H160, tag: BlockTag) -> Result<Vec<u8>> {
        parse_data(&self.rpc("eth_getCode", json!([addr_str(address), tag.as_param()]))?)
    }

    pub fn get_storage_at(&self, address: &H160, slot: &H256, tag: BlockTag) -> Result<U256> {
        parse_u256(&self.rpc(
            "eth_getStorageAt",
            json!([addr_str(address), hash_str(slot), tag.as_param()]),
        )?)
    }

    // -- transactions ----------------------------------------------------------

    pub fn estimate_gas(&self, tx: &CallTx) -> Result<u64> {
        parse_quantity_u64(&self.rpc("eth_estimateGas", json!([tx.to_json()]))?)
    }

    pub fn call(&self, tx: &CallTx, tag: BlockTag) -> Result<Vec<u8>> {
        parse_data(&self.rpc("eth_call", json!([tx.to_json(), tag.as_param()]))?)
    }

    pub fn gas_price(&self) -> Result<u128> {
        parse_quantity(&self.rpc("eth_gasPrice", json!([]))?)
    }

    pub fn max_priority_fee_per_gas(&self) -> Result<u128> {
        parse_quantity(&self.rpc("eth_maxPriorityFeePerGas", json!([]))?)
    }

    pub fn fee_history(
        &self,
        block_count: u64,
        newest: BlockTag,
        reward_percentiles: &[f64],
    ) -> Result<FeeHistory> {
        let v = self.rpc(
            "eth_feeHistory",
            json!([
                hex_quantity(block_count as u128),
                newest.as_param(),
                reward_percentiles
            ]),
        )?;
        let oldest = parse_quantity_u64(v.get("oldestBlock").unwrap_or(&Value::Null))?;
        let base_fee_per_gas = v
            .get("baseFeePerGas")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|x| parse_quantity(x).ok()).collect())
            .unwrap_or_default();
        let gas_used_ratio = v
            .get("gasUsedRatio")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_f64).collect())
            .unwrap_or_default();
        let reward = v
            .get("reward")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .map(|r| {
                        r.as_array()
                            .map(|c| c.iter().filter_map(|x| parse_quantity(x).ok()).collect())
                            .unwrap_or_default()
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(FeeHistory {
            oldest_block: oldest,
            base_fee_per_gas,
            gas_used_ratio,
            reward,
        })
    }

    pub fn send_raw_transaction(&self, raw: &[u8]) -> Result<H256> {
        let v = self.rpc("eth_sendRawTransaction", json!([hex_data(raw)]))?;
        let s = v
            .as_str()
            .ok_or_else(|| RpcError::Parse("expected tx hash string".into()))?;
        Ok(parse_h256(s)?)
    }

    pub fn get_transaction_receipt(&self, hash: &H256) -> Result<Option<TransactionReceipt>> {
        let v = self.rpc("eth_getTransactionReceipt", json!([hash_str(hash)]))?;
        if v.is_null() {
            return Ok(None);
        }
        Ok(Some(parse_receipt(&v)?))
    }

    pub fn get_transaction(&self, hash: &H256) -> Result<Option<Value>> {
        let v = self.rpc("eth_getTransactionByHash", json!([hash_str(hash)]))?;
        Ok(if v.is_null() { None } else { Some(v) })
    }

    pub fn get_block(&self, tag: BlockTag) -> Result<Option<Block>> {
        let v = self.rpc("eth_getBlockByNumber", json!([tag.as_param(), false]))?;
        if v.is_null() {
            return Ok(None);
        }
        Ok(Some(parse_block(&v)?))
    }

    /// Node-level tracing for the debugger (requires a node exposing `debug_*`,
    /// e.g. geth with debug api enabled, erigon, or anvil against real forks).
    pub fn debug_trace_transaction(&self, hash: &H256, trace_options: Value) -> Result<Value> {
        self.rpc(
            "debug_traceTransaction",
            json!([hash_str(hash), trace_options]),
        )
    }
}

// ---------------------------------------------------------------------------
// response parsing
// ---------------------------------------------------------------------------

fn need_str<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| RpcError::Parse(format!("missing/invalid field {key}")))
}

fn parse_receipt(v: &Value) -> Result<TransactionReceipt> {
    let status = match v.get("status") {
        Some(s) if !s.is_null() => Some(parse_quantity(s)? == 1),
        _ => None,
    };
    let txh = parse_h256(need_str(v, "transactionHash")?)?;
    let block_number = parse_quantity_u64(v.get("blockNumber").unwrap_or(&Value::Null))?;
    let from = crate::core::parse_address(need_str(v, "from")?)?;
    let to = match v.get("to").and_then(Value::as_str) {
        Some(s) => Some(crate::core::parse_address(s)?),
        None => None,
    };
    let contract_address = match v.get("contractAddress").and_then(Value::as_str) {
        Some(s) => Some(crate::core::parse_address(s)?),
        None => None,
    };
    let gas_used = parse_quantity(v.get("gasUsed").unwrap_or(&Value::Null))?;
    let effective_gas_price = match v.get("effectiveGasPrice") {
        Some(x) if !x.is_null() => Some(parse_quantity(x)?),
        _ => None,
    };
    let cumulative_gas_used = match v.get("cumulativeGasUsed") {
        Some(x) if !x.is_null() => Some(parse_quantity(x)?),
        _ => None,
    };
    let tx_type = match v.get("type") {
        Some(x) if !x.is_null() => Some(parse_quantity_u64(x)? as u8),
        _ => None,
    };
    let mut logs = Vec::new();
    if let Some(arr) = v.get("logs").and_then(Value::as_array) {
        for l in arr {
            logs.push(parse_log(l)?);
        }
    }
    Ok(TransactionReceipt {
        status,
        transaction_hash: txh,
        block_number,
        from,
        to,
        contract_address,
        gas_used,
        effective_gas_price,
        cumulative_gas_used,
        logs,
        tx_type,
    })
}

fn parse_log(v: &Value) -> Result<Log> {
    let address = crate::core::parse_address(need_str(v, "address")?)?;
    let mut topics = Vec::new();
    if let Some(arr) = v.get("topics").and_then(Value::as_array) {
        for t in arr {
            topics.push(parse_h256(t.as_str().unwrap_or_default())?);
        }
    }
    let data = match v.get("data").and_then(Value::as_str) {
        Some(s) => hex_to_bytes(s)?,
        None => Vec::new(),
    };
    let block_number = v
        .get("blockNumber")
        .map(parse_quantity_u64)
        .transpose()?
        .unwrap_or(0);
    let transaction_hash = v
        .get("transactionHash")
        .and_then(Value::as_str)
        .map(parse_h256)
        .transpose()?
        .unwrap_or_default();
    let log_index = v
        .get("logIndex")
        .map(parse_quantity_u64)
        .transpose()
        .ok()
        .flatten();
    let removed = v.get("removed").and_then(Value::as_bool).unwrap_or(false);
    Ok(Log {
        address,
        topics,
        data,
        block_number,
        transaction_hash,
        log_index,
        removed,
    })
}

fn parse_block(v: &Value) -> Result<Block> {
    let number = parse_quantity_u64(&serde_json::Value::String(
        need_str(v, "number")?.to_string(),
    ))?;
    let hash = v
        .get("hash")
        .and_then(Value::as_str)
        .map(parse_h256)
        .transpose()?;
    let parent_hash = v
        .get("parentHash")
        .and_then(Value::as_str)
        .map(parse_h256)
        .transpose()?;
    let timestamp = parse_quantity_u64(v.get("timestamp").unwrap_or(&Value::Null))?;
    let gas_used = parse_quantity(v.get("gasUsed").unwrap_or(&Value::Null))?;
    let gas_limit = parse_quantity(v.get("gasLimit").unwrap_or(&Value::Null))?;
    let base_fee_per_gas = match v.get("baseFeePerGas") {
        Some(x) if !x.is_null() => Some(parse_quantity(x)?),
        _ => None,
    };
    let mut transactions = Vec::new();
    if let Some(arr) = v.get("transactions").and_then(Value::as_array) {
        for t in arr {
            if let Some(s) = t.as_str() {
                transactions.push(parse_h256(s)?);
            }
        }
    }
    let miner = match v.get("miner").and_then(Value::as_str) {
        Some(s) => Some(crate::core::parse_address(s)?),
        None => None,
    };
    Ok(Block {
        number,
        hash,
        parent_hash,
        timestamp,
        gas_used,
        gas_limit,
        base_fee_per_gas,
        transactions,
        miner,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantity_roundtrip() {
        let v = json!("0x1a");
        assert_eq!(parse_quantity(&v).unwrap(), 26);
        assert_eq!(hex_quantity(26), "0x1a");
        assert_eq!(parse_quantity(&json!("0xff")).unwrap(), 255u128);
    }

    #[test]
    fn calltx_json() {
        let tx = CallTx {
            to: Some(H160::from_low_u64_be(1)),
            value: Some(U256::from(1u8)),
            data: vec![0xab],
            ..Default::default()
        };
        let j = tx.to_json();
        assert_eq!(j["to"], "0x0000000000000000000000000000000000000001");
        assert_eq!(j["value"], "0x1");
        assert_eq!(j["data"], "0xab");
    }

    #[test]
    fn parse_receipt_minimal() {
        let v = json!({
            "status": "0x1",
            "transactionHash": "0x0000000000000000000000000000000000000000000000000000000000000001",
            "blockNumber": "0x10",
            "from": "0x00000000000000000000000000000000000000aa",
            "to": "0x00000000000000000000000000000000000000bb",
            "contractAddress": null,
            "gasUsed": "0x5208",
            "effectiveGasPrice": "0x4a817c800",
            "logs": []
        });
        let r = parse_receipt(&v).unwrap();
        assert!(r.succeeded());
        assert_eq!(r.gas_used, 21000);
        assert_eq!(r.fee_wei(), 21_000u128 * 20_000_000_000u128);
    }
}
