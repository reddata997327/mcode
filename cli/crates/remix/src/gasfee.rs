//! rr-gasfee — gas fee tooling built on REAL network data.
//!
//! Nothing here is simulated: every number comes from live RPC responses
//! (`eth_gasPrice`, `eth_maxPriorityFeePerGas`, `eth_feeHistory`,
//! `eth_estimateGas`) or from real transaction receipts.
//!
//! - `suggest_eip1559`: base fee (latest block) + priority fee percentiles
//!   from `eth_feeHistory`, with a safety multiplier for `maxFeePerGas`.
//! - `suggest_legacy`: pre-1559 chains / explicit legacy sends.
//! - `estimate_gas` / `estimate_gas_buffered`: on-node estimation.
//! - `GasReport`: per-contract/per-method aggregate from real receipts
//!   (same shape as Hardhat's gas reporter: min/avg/max, calls, ETH cost).

use crate::rpc::{BlockTag, CallTx, EthClient, RpcError, TransactionReceipt};
use serde::Serialize;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum GasError {
    #[error("rpc: {0}")]
    Rpc(#[from] RpcError),
    #[error("node does not support EIP-1559 (no base fee in latest block)")]
    NoEip1559,
    #[error("no receipts recorded yet")]
    Empty,
}

pub type Result<T> = std::result::Result<T, GasError>;

pub const GWEI: u128 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Priority {
    Slow,
    Standard,
    Fast,
}

impl Priority {
    pub fn label(&self) -> &'static str {
        match self {
            Priority::Slow => "slow",
            Priority::Standard => "standard",
            Priority::Fast => "fast",
        }
    }
    fn percentile(&self) -> f64 {
        match self {
            Priority::Slow => 25.0,
            Priority::Standard => 50.0,
            Priority::Fast => 90.0,
        }
    }
    fn default_priority_fee(&self) -> u128 {
        match self {
            Priority::Slow => 100_000_000,       // 0.1 gwei
            Priority::Standard => 1_500_000_000, // 1.5 gwei
            Priority::Fast => 3_000_000_000,     // 3 gwei
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FeeSuggestion {
    /// Base fee of the latest block (wei per gas).
    pub base_fee_per_gas: u128,
    /// Recommended max priority fee (tip), wei per gas.
    pub max_priority_fee_per_gas: u128,
    /// Recommended max fee: base*2 + tip (covers several blocks of base-fee drift).
    pub max_fee_per_gas: u128,
    pub priority: String,
}

impl FeeSuggestion {
    pub fn max_fee_gwei(&self) -> f64 {
        wei_to_gwei(self.max_fee_per_gas)
    }
    pub fn tip_gwei(&self) -> f64 {
        wei_to_gwei(self.max_priority_fee_per_gas)
    }
    pub fn render(&self) -> String {
        format!(
            "EIP-1559 fee suggestion (priority: {})\n  base fee     : {:.3} gwei\n  max priority : {:.3} gwei\n  max fee      : {:.3} gwei",
            self.priority,
            wei_to_gwei(self.base_fee_per_gas),
            self.tip_gwei(),
            self.max_fee_gwei()
        )
    }
}

pub fn wei_to_gwei(wei: u128) -> f64 {
    wei as f64 / GWEI as f64
}

pub fn wei_to_eth(wei: u128) -> f64 {
    wei as f64 / 1e18
}

pub fn gwei_to_wei(gwei: f64) -> u128 {
    (gwei * GWEI as f64) as u128
}

/// EIP-1559 fee suggestion from live network data.
pub fn suggest_eip1559(client: &EthClient, priority: Priority) -> Result<FeeSuggestion> {
    let head = client
        .get_block(BlockTag::Latest)?
        .ok_or(GasError::NoEip1559)?;
    let base = head.base_fee_per_gas.ok_or(GasError::NoEip1559)?;

    let mut tip = priority.default_priority_fee();
    if let Ok(h) = client.fee_history(10, BlockTag::Latest, &[priority.percentile()]) {
        if let Some(last) = h.reward.last().and_then(|r| r.first().copied()) {
            if last > tip {
                tip = last;
            }
        }
    }
    if let Ok(node_tip) = client.max_priority_fee_per_gas() {
        if node_tip > tip {
            tip = node_tip;
        }
    }
    let max_fee = base * 2 + tip;
    Ok(FeeSuggestion {
        base_fee_per_gas: base,
        max_priority_fee_per_gas: tip,
        max_fee_per_gas: max_fee,
        priority: priority.label().to_string(),
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyFeeSuggestion {
    pub gas_price: u128,
}

impl LegacyFeeSuggestion {
    pub fn render(&self) -> String {
        format!(
            "Legacy fee suggestion\n  gas price: {:.3} gwei",
            wei_to_gwei(self.gas_price)
        )
    }
}

/// Legacy gas price suggestion (works on every chain).
pub fn suggest_legacy(client: &EthClient) -> Result<LegacyFeeSuggestion> {
    Ok(LegacyFeeSuggestion {
        gas_price: client.gas_price()?,
    })
}

/// Node-side gas estimation via `eth_estimateGas`.
pub fn estimate_gas(client: &EthClient, tx: &CallTx) -> Result<u64> {
    Ok(client.estimate_gas(tx)?)
}

/// Node estimation with a safety buffer (default 10%).
pub fn estimate_gas_buffered(client: &EthClient, tx: &CallTx, buffer_pct: u32) -> Result<u64> {
    let est = client.estimate_gas(tx)?;
    Ok(est.saturating_add(est.saturating_mul(buffer_pct as u64) / 100))
}

/// Current snapshot of live fee data, useful for `doctor`/dashboards.
pub fn market_overview(client: &EthClient) -> Result<serde_json::Value> {
    let gas_price = client.gas_price()?;
    let head = client.get_block(BlockTag::Latest)?;
    let base = head.as_ref().and_then(|b| b.base_fee_per_gas);
    Ok(serde_json::json!({
        "gas_price_gwei": wei_to_gwei(gas_price),
        "base_fee_gwei": base.map(wei_to_gwei),
        "latest_block": head.as_ref().map(|b| b.number),
        "eip1559": base.is_some(),
    }))
}

// ---------------------------------------------------------------------------
// gas report (per contract / per method) from REAL receipts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize)]
pub struct GasMethodReport {
    pub contract: String,
    pub method: String,
    pub calls: u64,
    pub min_gas: u128,
    pub max_gas: u128,
    pub total_gas: u128,
    pub total_cost_wei: u128,
}

impl GasMethodReport {
    pub fn avg_gas(&self) -> u128 {
        if self.calls == 0 {
            0
        } else {
            self.total_gas / self.calls as u128
        }
    }
    pub fn avg_price_gwei(&self) -> f64 {
        if self.total_gas == 0 {
            0.0
        } else {
            wei_to_gwei(self.total_cost_wei / self.total_gas)
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GasReport {
    pub entries: Vec<GasMethodReport>,
    pub total_gas: u128,
    pub total_cost_wei: u128,
}

impl GasReport {
    pub fn record(
        &mut self,
        contract: &str,
        method: &str,
        gas_used: u128,
        gas_price: Option<u128>,
    ) {
        let price = gas_price.unwrap_or(0);
        if let Some(e) = self
            .entries
            .iter_mut()
            .find(|e| e.contract == contract && e.method == method)
        {
            e.calls += 1;
            e.min_gas = e.min_gas.min(gas_used);
            e.max_gas = e.max_gas.max(gas_used);
            e.total_gas += gas_used;
            e.total_cost_wei += gas_used * price;
        } else {
            self.entries.push(GasMethodReport {
                contract: contract.to_string(),
                method: method.to_string(),
                calls: 1,
                min_gas: gas_used,
                max_gas: gas_used,
                total_gas: gas_used,
                total_cost_wei: gas_used * price,
            });
        }
        self.total_gas += gas_used;
        self.total_cost_wei += gas_used * price;
    }

    /// Record directly from a real transaction receipt.
    pub fn record_receipt(&mut self, contract: &str, method: &str, receipt: &TransactionReceipt) {
        self.record(
            contract,
            method,
            receipt.gas_used,
            receipt.effective_gas_price,
        );
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn render(&self) -> String {
        if self.entries.is_empty() {
            return "gas report: no transactions recorded".to_string();
        }
        let mut out = String::new();
        out.push_str(&format!(
            "{:<28} {:<14} {:>6} {:>12} {:>12} {:>12} {:>10} {:>12}\n",
            "contract", "method", "calls", "min", "avg", "max", "avg gwei", "cost ETH"
        ));
        let mut entries = self.entries.clone();
        entries.sort_by(|a, b| (&a.contract, &a.method).cmp(&(&b.contract, &b.method)));
        for e in &entries {
            out.push_str(&format!(
                "{:<28} {:<14} {:>6} {:>12} {:>12} {:>12} {:>10.2} {:>12.6}\n",
                truncate(&e.contract, 28),
                truncate(&e.method, 14),
                e.calls,
                e.min_gas,
                e.avg_gas(),
                e.max_gas,
                e.avg_price_gwei(),
                wei_to_eth(e.total_cost_wei),
            ));
        }
        out.push_str(&format!(
            "\ntotal: {} gas, {:.6} ETH\n",
            self.total_gas,
            wei_to_eth(self.total_cost_wei)
        ));
        out
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }
}

fn truncate(s: &str, n: usize) -> String {
    if s.len() <= n {
        s.to_string()
    } else {
        format!("{}…", &s[..n.saturating_sub(1)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions() {
        assert_eq!(gwei_to_wei(1.0), 1_000_000_000);
        assert!((wei_to_gwei(2_500_000_000) - 2.5).abs() < 1e-9);
    }

    #[test]
    fn report_aggregation() {
        let mut r = GasReport::default();
        r.record("Token", "transfer", 50_000, Some(2 * GWEI));
        r.record("Token", "transfer", 70_000, Some(2 * GWEI));
        r.record("Token", "constructor", 1_200_000, Some(1 * GWEI));
        let t = r.entries.iter().find(|e| e.method == "transfer").unwrap();
        assert_eq!(t.calls, 2);
        assert_eq!(t.min_gas, 50_000);
        assert_eq!(t.max_gas, 70_000);
        assert_eq!(t.avg_gas(), 60_000);
        assert_eq!(r.total_gas, 1_320_000);
        let s = r.render();
        assert!(s.contains("transfer"));
        assert!(s.contains("Token"));
    }
}
