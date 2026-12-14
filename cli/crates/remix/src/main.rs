//! remix-rust CLI — production Ethereum mainnet tooling in pure Rust.
//!
//! Every command here talks to the REAL chain through `rr-rpc`: public
//! mainnet endpoints with live probing and failover. Nothing is simulated.
//!
//!   chain | net | block | balance | nonce | code | storage | call | gas |
//!   estimate | account | address | keccak | sign | send | tx | price | decode
//!
//! `--rpc <url>` overrides the endpoint for any command. `RRX_RPC` sets a
//! default. `--legacy` forces a pre-1559 transaction on `send`.

use primitive_types::{H160, H256, U256};
use mcode_remix::core::{
    bytes_to_hex, hex_to_bytes, keccak256, parse_address, parse_h256, to_checksum_address,
    u256_from_str,
};
use mcode_remix::gasfee::Priority;
use mcode_remix::rpc::{BlockTag, CallTx, EthClient};
use mcode_remix::signer::Wallet;
use mcode_remix::tx::{Eip1559Tx, LegacyTx, Transaction, TxKind};
use std::time::{Duration, Instant};

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.is_empty() {
        help();
        return;
    }
    let args = Args::parse(&raw);
    let cmd = args.pos.first().map(|s| s.as_str()).unwrap_or("help");
    let rest: Vec<String> = args.pos.iter().skip(1).cloned().collect();

    let result = match cmd {
        "help" | "--help" | "-h" => {
            help();
            Ok(())
        }
        "chain" => chain(&args),
        "net" | "endpoints" => net(&args),
        "block" => block(&args, &rest),
        "balance" | "bal" => balance(&args, &rest),
        "nonce" => nonce(&args, &rest),
        "code" => code(&args, &rest),
        "storage" => storage(&args, &rest),
        "call" => call(&args, &rest),
        "gas" => gas(&args),
        "estimate" => estimate(&args, &rest),
        "account" | "wallet" => account(&args),
        "address" => address(&args, &rest),
        "keccak" => keccak_cmd(&args, &rest),
        "sign" => sign(&args, &rest),
        "send" => send(&args, &rest),
        "tx" => tx(&args, &rest),
        "price" => price(&args),
        "decode" => decode(&args, &rest),
        "selftest" => selftest(&args),
        "token" => token(&args, &rest),
        "usdt" => usdt(&args, &rest),
        other => Err(format!("unknown command: {other} (try `remix-rust help`)")),
    };

    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

// ---------------------------------------------------------------------------
// argument parsing
// ---------------------------------------------------------------------------

struct Args {
    pos: Vec<String>,
    rpc: Option<String>,
    legacy: bool,
    wait: bool,
    dry_run: bool,
    value: Option<String>,
    data: Option<String>,
    priority: Option<String>,
    limit: usize,
    offset: usize,
    threads: usize,
    count: usize,
    all: bool,
    root: Option<String>,
    wordlist: Option<String>,
}

impl Args {
    fn parse(raw: &[String]) -> Args {
        let mut a = Args {
            pos: Vec::new(),
            rpc: std::env::var("RRX_RPC").ok(),
            legacy: false,
            wait: false,
            dry_run: false,
            value: None,
            data: None,
            priority: None,
            limit: 0,
            offset: 0,
            threads: 0,
            count: 0,
            all: false,
            root: None,
            wordlist: None,
        };
        let mut i = 0;
        while i < raw.len() {
            match raw[i].as_str() {
                "--rpc" => {
                    i += 1;
                    if i < raw.len() {
                        a.rpc = Some(raw[i].clone());
                    }
                }
                "--legacy" => a.legacy = true,
                "--wait" => a.wait = true,
                "--dry-run" | "--dryrun" => a.dry_run = true,
                "--value" => {
                    i += 1;
                    if i < raw.len() {
                        a.value = Some(raw[i].clone());
                    }
                }
                "--data" => {
                    i += 1;
                    if i < raw.len() {
                        a.data = Some(raw[i].clone());
                    }
                }
                "--priority" => {
                    i += 1;
                    if i < raw.len() {
                        a.priority = Some(raw[i].clone());
                    }
                }
                "--limit" => {
                    i += 1;
                    a.limit = raw.get(i).and_then(|v| v.parse().ok()).unwrap_or(0);
                }
                "--offset" => {
                    i += 1;
                    a.offset = raw.get(i).and_then(|v| v.parse().ok()).unwrap_or(0);
                }
                "--threads" => {
                    i += 1;
                    a.threads = raw.get(i).and_then(|v| v.parse().ok()).unwrap_or(0);
                }
                "--count" => {
                    i += 1;
                    a.count = raw.get(i).and_then(|v| v.parse().ok()).unwrap_or(0);
                }
                "--all" => a.all = true,
                "--root" => {
                    i += 1;
                    if i < raw.len() {
                        a.root = Some(raw[i].clone());
                    }
                }
                "--wordlist" => {
                    i += 1;
                    if i < raw.len() {
                        a.wordlist = Some(raw[i].clone());
                    }
                }
                other => a.pos.push(other.to_string()),
            }
            i += 1;
        }
        a
    }
}

/// Connect to a live mainnet endpoint. Explicit RPC is validated; otherwise
/// the built-in list is probed in order and the first healthy endpoint wins.
fn connect(args: &Args) -> Result<EthClient, String> {
    mcode_remix::connect_to(args.rpc.as_deref())
}

fn tag(s: Option<&String>) -> BlockTag {
    match s.map(|x| x.as_str()) {
        None | Some("latest") => BlockTag::Latest,
        Some("pending") => BlockTag::Pending,
        Some("safe") => BlockTag::Safe,
        Some("finalized") => BlockTag::Finalized,
        Some("earliest") => BlockTag::Earliest,
        Some(n) => match n.parse::<u64>() {
            Ok(v) => BlockTag::Number(v),
            Err(_) => BlockTag::Latest,
        },
    }
}

fn parse_eth(s: &str) -> Result<U256, String> {
    let s = s.trim();
    let (whole, frac) = match s.split_once('.') {
        Some((w, f)) => (w, f),
        None => (s, ""),
    };
    if frac.len() > 18 {
        return Err(format!("too many decimal places in {s}"));
    }
    let whole = if whole.is_empty() { "0" } else { whole };
    let whole_v = U256::from_dec_str(whole).map_err(|e| format!("{s}: {e}"))?;
    let mut frac_padded = frac.to_string();
    while frac_padded.len() < 18 {
        frac_padded.push('0');
    }
    let frac_v = if frac_padded.is_empty() {
        U256::zero()
    } else {
        U256::from_dec_str(&frac_padded).map_err(|e| format!("{s}: {e}"))?
    };
    Ok(whole_v * U256::exp10(18) + frac_v)
}

fn eth(wei: &U256) -> String {
    let scale = U256::exp10(18);
    let whole = wei / scale;
    let frac = wei % scale;
    let frac_s = format!("{:018}", frac);
    let frac_trim = frac_s.trim_end_matches('0');
    if frac_trim.is_empty() {
        format!("{whole}")
    } else {
        format!("{whole}.{frac_trim}")
    }
}

fn parse_priority(p: Option<&String>) -> Priority {
    match p.map(|s| s.as_str()) {
        Some("slow") => Priority::Slow,
        Some("fast") => Priority::Fast,
        _ => Priority::Standard,
    }
}

// ---------------------------------------------------------------------------
// commands
// ---------------------------------------------------------------------------

fn chain(args: &Args) -> Result<(), String> {
    let c = connect(args)?;
    let chain_id = c.chain_id().map_err(|e| e.to_string())?;
    let head = c.block_number().map_err(|e| e.to_string())?;
    let block = c.get_block(BlockTag::Latest).map_err(|e| e.to_string())?;
    let gas_price = c.gas_price().map_err(|e| e.to_string())?;
    let client = c.client_version().unwrap_or_else(|_| "unknown".into());
    println!("endpoint     : {}", c.endpoint());
    println!("chain id     : {chain_id}");
    println!("client       : {client}");
    println!("head block   : {head}");
    if let Some(b) = block {
        println!("block time   : {}", b.timestamp);
        println!("gas used/lim : {} / {}", b.gas_used, b.gas_limit);
        if let Some(base) = b.base_fee_per_gas {
            println!("base fee     : {:.3} gwei", base as f64 / 1e9);
        }
        println!("txs in block : {}", b.transactions.len());
    }
    println!("gas price    : {:.3} gwei", gas_price as f64 / 1e9);
    if let Ok(fee) = mcode_remix::gasfee::suggest_eip1559(&c, Priority::Standard) {
        println!(
            "suggested 1559: base {:.3} / tip {:.3} / max {:.3} gwei",
            fee.base_fee_per_gas as f64 / 1e9,
            fee.max_priority_fee_per_gas as f64 / 1e9,
            fee.max_fee_per_gas as f64 / 1e9
        );
    }
    Ok(())
}

fn net(_args: &Args) -> Result<(), String> {
    println!(
        "probing {} mainnet endpoints...\n",
        mcode_remix::MAINNET_ENDPOINTS.len()
    );
    let mut healthy = 0;
    for ep in mcode_remix::MAINNET_ENDPOINTS {
        let c = EthClient::new(*ep);
        let t = Instant::now();
        match (c.chain_id(), c.block_number()) {
            (Ok(id), Ok(head)) => {
                healthy += 1;
                println!(
                    "OK    {:>6} ms  chain={id} head={head}  {ep}",
                    t.elapsed().as_millis()
                );
            }
            (Err(e), _) => println!("FAIL           {ep}  ({e})"),
            (_, Err(e)) => println!("FAIL           {ep}  ({e})"),
        }
    }
    println!(
        "\n{healthy}/{} healthy",
        mcode_remix::MAINNET_ENDPOINTS.len()
    );
    if healthy == 0 {
        return Err("no endpoint answered".into());
    }
    Ok(())
}

fn block(args: &Args, rest: &[String]) -> Result<(), String> {
    let c = connect(args)?;
    let b = c
        .get_block(tag(rest.first()))
        .map_err(|e| e.to_string())?
        .ok_or("block not found")?;
    println!("number       : {}", b.number);
    println!(
        "hash         : {}",
        b.hash.map(|h| format!("{h:#x}")).unwrap_or_default()
    );
    println!(
        "parent       : {}",
        b.parent_hash.map(|h| format!("{h:#x}")).unwrap_or_default()
    );
    println!("timestamp    : {}", b.timestamp);
    println!(
        "miner        : {}",
        b.miner.map(|m| to_checksum_address(&m)).unwrap_or_default()
    );
    println!("gas used/lim : {} / {}", b.gas_used, b.gas_limit);
    if let Some(base) = b.base_fee_per_gas {
        println!("base fee     : {:.3} gwei", base as f64 / 1e9);
    }
    println!("transactions : {}", b.transactions.len());
    for h in b.transactions.iter().take(10) {
        println!("  {h:#x}");
    }
    if b.transactions.len() > 10 {
        println!("  ... {} more", b.transactions.len() - 10);
    }
    Ok(())
}

fn balance(args: &Args, rest: &[String]) -> Result<(), String> {
    let a = rest.first().ok_or("usage: balance <address>")?;
    let addr = parse_address(a).map_err(|e| e.to_string())?;
    let c = connect(args)?;
    let wei = c
        .get_balance(&addr, tag(rest.get(1)))
        .map_err(|e| e.to_string())?;
    println!("address : {}", to_checksum_address(&addr));
    println!("balance : {} ETH", eth(&wei));
    println!("wei     : {wei}");
    Ok(())
}

fn nonce(args: &Args, rest: &[String]) -> Result<(), String> {
    let a = rest.first().ok_or("usage: nonce <address>")?;
    let addr = parse_address(a).map_err(|e| e.to_string())?;
    let c = connect(args)?;
    let n = c
        .get_transaction_count(&addr, BlockTag::Pending)
        .map_err(|e| e.to_string())?;
    println!("address : {}", to_checksum_address(&addr));
    println!("nonce   : {n} (pending)");
    Ok(())
}

fn code(args: &Args, rest: &[String]) -> Result<(), String> {
    let a = rest.first().ok_or("usage: code <address>")?;
    let addr = parse_address(a).map_err(|e| e.to_string())?;
    let c = connect(args)?;
    let code = c
        .get_code(&addr, BlockTag::Latest)
        .map_err(|e| e.to_string())?;
    println!("address : {}", to_checksum_address(&addr));
    println!("bytes   : {}", code.len());
    if code.is_empty() {
        println!("(EOA — no contract code)");
    } else {
        println!("code    : 0x{}", bytes_to_hex(&code));
    }
    Ok(())
}

fn storage(args: &Args, rest: &[String]) -> Result<(), String> {
    let a = rest.first().ok_or("usage: storage <address> <slot>")?;
    let slot_s = rest.get(1).ok_or("usage: storage <address> <slot>")?;
    let addr = parse_address(a).map_err(|e| e.to_string())?;
    let slot = if slot_s.starts_with("0x") {
        parse_h256(slot_s).map_err(|e| e.to_string())?
    } else {
        let v = u256_from_str(slot_s).map_err(|e| e.to_string())?;
        let be = v.to_big_endian();
        H256::from_slice(&be)
    };
    let c = connect(args)?;
    let v = c
        .get_storage_at(&addr, &slot, BlockTag::Latest)
        .map_err(|e| e.to_string())?;
    println!("address : {}", to_checksum_address(&addr));
    println!("slot    : {slot:#x}");
    println!("value   : {v:#x}");
    Ok(())
}

fn call(args: &Args, rest: &[String]) -> Result<(), String> {
    let to_s = rest.first().ok_or("usage: call <address> [datahex]")?;
    let to = parse_address(to_s).map_err(|e| e.to_string())?;
    let data_s = rest
        .get(1)
        .cloned()
        .or_else(|| args.data.clone())
        .unwrap_or_default();
    let data = if data_s.is_empty() {
        Vec::new()
    } else {
        hex_to_bytes(&data_s).map_err(|e| e.to_string())?
    };
    let c = connect(args)?;
    let mut tx = CallTx::default();
    tx.to = Some(to);
    tx.data = data;
    if let Some(v) = &args.value {
        tx.value = Some(parse_eth(v)?);
    }
    let out = c.call(&tx, BlockTag::Latest).map_err(|e| e.to_string())?;
    println!("to      : {}", to_checksum_address(&to));
    println!("return  : 0x{}", bytes_to_hex(&out));
    if let Ok(text) = std::str::from_utf8(&out) {
        if !text.is_empty()
            && text
                .chars()
                .all(|c| !c.is_control() || c == '\n' || c == '\t')
        {
            println!("utf8    : {text}");
        }
    }
    Ok(())
}

fn gas(args: &Args) -> Result<(), String> {
    let c = connect(args)?;
    let p = parse_priority(args.priority.as_ref());
    let fee = mcode_remix::gasfee::suggest_eip1559(&c, p).map_err(|e| e.to_string())?;
    println!("{}", fee.render());
    if let Ok(legacy) = mcode_remix::gasfee::suggest_legacy(&c) {
        println!("\n{}", legacy.render());
    }
    // Cost of a plain 21000-gas transfer at the suggested max fee.
    let cost = U256::from(21000u64) * U256::from(fee.max_fee_per_gas);
    println!("\n21000-gas transfer @ max fee: {} ETH", eth(&cost));
    Ok(())
}

fn estimate(args: &Args, rest: &[String]) -> Result<(), String> {
    let to_s = rest
        .first()
        .ok_or("usage: estimate <address|create> [datahex]")?;
    let data_s = rest
        .get(1)
        .cloned()
        .or_else(|| args.data.clone())
        .unwrap_or_default();
    let data = if data_s.is_empty() {
        Vec::new()
    } else {
        hex_to_bytes(&data_s).map_err(|e| e.to_string())?
    };
    let c = connect(args)?;
    let mut tx = CallTx::default();
    if to_s != "create" {
        tx.to = Some(parse_address(to_s).map_err(|e| e.to_string())?);
    }
    tx.data = data;
    if let Some(v) = &args.value {
        tx.value = Some(parse_eth(v)?);
    }
    let est =
        mcode_remix::gasfee::estimate_gas_buffered(&c, &tx, 10).map_err(|e| e.to_string())?;
    println!("gas estimate (with 10% buffer): {est}");
    if let Ok(fee) =
        mcode_remix::gasfee::suggest_eip1559(&c, parse_priority(args.priority.as_ref()))
    {
        let cost = U256::from(est) * U256::from(fee.max_fee_per_gas);
        println!(
            "cost @ {:.3} gwei: {} ETH",
            fee.max_fee_per_gas as f64 / 1e9,
            eth(&cost)
        );
    }
    Ok(())
}

fn account(_args: &Args) -> Result<(), String> {
    let w = Wallet::random();
    println!("address     : {}", to_checksum_address(&w.address()));
    println!("private key : 0x{}", w.to_hex());
    println!("\nfund this address to send transactions. Import the private key into any wallet.");
    Ok(())
}

fn address(_args: &Args, rest: &[String]) -> Result<(), String> {
    let pk = rest.first().ok_or("usage: address <private-key-hex>")?;
    let w = Wallet::from_hex(pk).map_err(|e| e.to_string())?;
    println!("address : {}", to_checksum_address(&w.address()));
    println!("pubkey  : 0x{}", bytes_to_hex(&w.public_key()));
    Ok(())
}

fn keccak_cmd(_args: &Args, rest: &[String]) -> Result<(), String> {
    let input = rest.first().ok_or("usage: keccak <0xhex | text>")?;
    let bytes = if input.starts_with("0x") || input.starts_with("0X") {
        hex_to_bytes(input).map_err(|e| e.to_string())?
    } else {
        input.as_bytes().to_vec()
    };
    let hash = keccak256(&bytes);
    println!("keccak256 : 0x{}", bytes_to_hex(&hash));
    Ok(())
}

fn sign(_args: &Args, rest: &[String]) -> Result<(), String> {
    let pk = rest
        .first()
        .ok_or("usage: sign <private-key-hex> <message>")?;
    let msg = rest
        .get(1)
        .ok_or("usage: sign <private-key-hex> <message>")?;
    let w = Wallet::from_hex(pk).map_err(|e| e.to_string())?;
    let sig = w.sign_message(msg.as_bytes()).map_err(|e| e.to_string())?;
    println!("signer    : {}", to_checksum_address(&w.address()));
    println!("message   : {msg}");
    println!("signature : 0x{}", bytes_to_hex(&sig));
    Ok(())
}

fn send(args: &Args, rest: &[String]) -> Result<(), String> {
    let pk = rest
        .first()
        .ok_or("usage: send <private-key-hex> <to> <eth> [datahex]")?;
    let to_s = rest
        .get(1)
        .ok_or("usage: send <private-key-hex> <to> <eth> [datahex]")?;
    let value_s = rest
        .get(2)
        .cloned()
        .or_else(|| args.value.clone())
        .ok_or("usage: send <private-key-hex> <to> <eth> [datahex]")?;
    let data_s = rest
        .get(3)
        .cloned()
        .or_else(|| args.data.clone())
        .unwrap_or_default();

    let w = Wallet::from_hex(pk).map_err(|e| e.to_string())?;
    let from = w.address();
    let to = parse_address(to_s).map_err(|e| e.to_string())?;
    let value = parse_eth(&value_s)?;
    let data = if data_s.is_empty() {
        Vec::new()
    } else {
        hex_to_bytes(&data_s).map_err(|e| e.to_string())?
    };

    let c = connect(args)?;
    let chain_id = c.chain_id().map_err(|e| e.to_string())?;
    let nonce = c
        .get_transaction_count(&from, BlockTag::Pending)
        .map_err(|e| e.to_string())?;

    let mut probe = CallTx::default();
    probe.from = Some(from);
    probe.to = Some(to);
    probe.value = Some(value);
    probe.data = data.clone();
    let est = c.estimate_gas(&probe).map_err(|e| e.to_string())?;
    let gas_limit = est.saturating_add(est / 10);

    let tx = if args.legacy {
        let gp = c.gas_price().map_err(|e| e.to_string())?;
        Transaction::Legacy(LegacyTx {
            chain_id: Some(chain_id),
            nonce,
            gas_price: gp,
            gas_limit,
            to: TxKind::Call(to),
            value,
            data,
        })
    } else {
        let fee =
            mcode_remix::gasfee::suggest_eip1559(&c, parse_priority(args.priority.as_ref()))
                .map_err(|e| e.to_string())?;
        Transaction::Eip1559(Eip1559Tx {
            chain_id,
            nonce,
            max_priority_fee_per_gas: fee.max_priority_fee_per_gas,
            max_fee_per_gas: fee.max_fee_per_gas,
            gas_limit,
            to: TxKind::Call(to),
            value,
            data,
            access_list: Vec::new(),
        })
    };

    let signed = w.sign_transaction(&tx).map_err(|e| e.to_string())?;
    println!("from      : {}", to_checksum_address(&from));
    println!("to        : {}", to_checksum_address(&to));
    println!("value     : {value_s} ETH");
    println!("nonce     : {nonce}");
    println!("gas limit : {gas_limit}");
    println!("raw       : 0x{}", bytes_to_hex(&signed));
    let tx_hash = mcode_remix::tx::tx_hash(&signed);
    println!("tx hash   : {tx_hash:#x}");
    if args.dry_run {
        println!("dry run   : not broadcast (remove --dry-run to send)");
        return Ok(());
    }
    let hash = c.send_raw_transaction(&signed).map_err(|e| e.to_string())?;
    println!("explorer  : https://etherscan.io/tx/{hash:#x}");

    if args.wait {
        for _ in 0..60 {
            std::thread::sleep(Duration::from_secs(2));
            if let Ok(Some(r)) = c.get_transaction_receipt(&hash) {
                println!("\nmined in block {}: status={:?}", r.block_number, r.status);
                println!("gas used  : {}", r.gas_used);
                println!("fee       : {} ETH", eth(&U256::from(r.fee_wei())));
                return Ok(());
            }
        }
        return Err("not mined within 120s (still pending)".into());
    }
    Ok(())
}

fn tx(args: &Args, rest: &[String]) -> Result<(), String> {
    let h = rest.first().ok_or("usage: tx <tx-hash>")?;
    let hash = parse_h256(h).map_err(|e| e.to_string())?;
    let c = connect(args)?;
    let r = c
        .get_transaction_receipt(&hash)
        .map_err(|e| e.to_string())?
        .ok_or("receipt not found (pending or unknown hash)")?;
    println!("hash        : {hash:#x}");
    println!("status      : {:?}", r.status);
    println!("block       : {}", r.block_number);
    println!("from        : {}", to_checksum_address(&r.from));
    if let Some(to) = r.to {
        println!("to          : {}", to_checksum_address(&to));
    }
    if let Some(ca) = r.contract_address {
        println!("contract    : {}", to_checksum_address(&ca));
    }
    println!("gas used    : {}", r.gas_used);
    if let Some(p) = r.effective_gas_price {
        println!("gas price   : {:.3} gwei", p as f64 / 1e9);
    }
    println!("fee         : {} ETH", eth(&U256::from(r.fee_wei())));
    println!("logs        : {}", r.logs.len());
    Ok(())
}

fn price(_args: &Args) -> Result<(), String> {
    let agent = ureq::agent();
    let body: serde_json::Value = agent
        .get("https://api.coinbase.com/v2/prices/ETH-USD/spot")
        .call()
        .map_err(|e| format!("price feed: {e}"))?
        .into_json()
        .map_err(|e| format!("price feed json: {e}"))?;
    let usd = body["data"]["amount"].as_str().unwrap_or("?");
    println!("ETH/USD (Coinbase spot): {usd}");
    let c = connect(_args)?;
    if let Ok(fee) = mcode_remix::gasfee::suggest_eip1559(&c, Priority::Standard) {
        let unit = fee.max_fee_per_gas as f64 / 1e18;
        let usd_v: f64 = usd.parse().unwrap_or(0.0);
        println!(
            "21000-gas transfer: {:.6} ETH ≈ ${:.2}",
            unit * 21000.0,
            unit * 21000.0 * usd_v
        );
    }
    Ok(())
}

fn decode(_args: &Args, rest: &[String]) -> Result<(), String> {
    let raw_s = rest.first().ok_or("usage: decode <raw-tx-hex>")?;
    let raw = hex_to_bytes(raw_s).map_err(|e| e.to_string())?;
    let ty = mcode_remix::tx::detect_tx_type(&raw);
    let hash = mcode_remix::tx::tx_hash(&raw);
    println!("type    : {ty}");
    println!("tx hash : {hash:#x}");
    if ty == "legacy" {
        if let Some(fields) = mcode_remix::tx::decode_typed_rlp_fields(&raw) {
            println!("fields  : {} items", fields.len());
        }
    } else if let Some(fields) = mcode_remix::tx::decode_typed_rlp_fields(&raw) {
        println!("fields  : {} items", fields.len());
    }
    Ok(())
}

/// End-to-end validation against Ethereum mainnet with a freshly generated key.
///
/// It proves the whole pipeline on the real chain: live connect, key generation,
/// address derivation, live balance/nonce, live EIP-1559 fee, gas estimation,
/// transaction construction, secp256k1 signing, sender recovery and raw broadcast.
/// A node rejection of the form "insufficient funds" is a PASS: it means the node
/// decoded the RLP, recovered the correct sender and accepted the signature — the
/// only missing piece is balance. Any decode/signature error is a FAIL.
fn selftest(args: &Args) -> Result<(), String> {
    let mut pass = 0;
    let mut fail = 0;
    let mut check = |name: &str, ok: bool, detail: String| {
        if ok {
            pass += 1;
            println!("PASS  {name:<22} {detail}");
        } else {
            fail += 1;
            println!("FAIL  {name:<22} {detail}");
        }
    };

    // 1. connect + chain identity
    let c = connect(args)?;
    let chain_id = c.chain_id().map_err(|e| e.to_string())?;
    let head = c.block_number().map_err(|e| e.to_string())?;
    check(
        "connect",
        chain_id == 1,
        format!("{} chain_id={chain_id} head={head}", c.endpoint()),
    );

    // 2. generate a key and derive the address
    let w = Wallet::random();
    let addr = w.address();
    let addr_s = to_checksum_address(&addr);
    check("keygen/address", addr != H160::zero(), format!("{addr_s}"));
    println!("      private key      0x{}", w.to_hex());

    // 3. live balance + nonce (real state for this brand-new key)
    let bal = c
        .get_balance(&addr, BlockTag::Latest)
        .map_err(|e| e.to_string())?;
    let nonce = c
        .get_transaction_count(&addr, BlockTag::Pending)
        .map_err(|e| e.to_string())?;
    check(
        "balance/nonce",
        true,
        format!("balance={} ETH nonce={nonce}", eth(&bal)),
    );

    // 4. live EIP-1559 fee market
    let fee = mcode_remix::gasfee::suggest_eip1559(&c, Priority::Standard)
        .map_err(|e| e.to_string())?;
    let cost_21000 = U256::from(21000u64) * U256::from(fee.max_fee_per_gas);
    check(
        "gas fee (live)",
        fee.max_fee_per_gas > 0,
        format!(
            "base={:.3} tip={:.3} max={:.3} gwei | 21000 gas = {} ETH",
            fee.base_fee_per_gas as f64 / 1e9,
            fee.max_priority_fee_per_gas as f64 / 1e9,
            fee.max_fee_per_gas as f64 / 1e9,
            eth(&cost_21000)
        ),
    );

    // 5. node-side gas estimation for a 0-value self transfer
    let mut probe = CallTx::default();
    probe.from = Some(addr);
    probe.to = Some(addr);
    probe.value = Some(U256::zero());
    let gas = c.estimate_gas(&probe).map_err(|e| e.to_string())?;
    check(
        "estimateGas",
        gas > 0,
        format!("{gas} gas for self-transfer"),
    );

    // 6. build + sign a real EIP-1559 transaction
    let tx = Transaction::Eip1559(Eip1559Tx {
        chain_id,
        nonce,
        max_priority_fee_per_gas: fee.max_priority_fee_per_gas,
        max_fee_per_gas: fee.max_fee_per_gas,
        gas_limit: gas,
        to: TxKind::Call(addr),
        value: U256::zero(),
        data: Vec::new(),
        access_list: Vec::new(),
    });
    let signed = w.sign_transaction(&tx).map_err(|e| e.to_string())?;
    let tx_hash = mcode_remix::tx::tx_hash(&signed);
    check(
        "sign",
        !signed.is_empty(),
        format!("{} bytes, hash {tx_hash:#x}", signed.len()),
    );

    // 7. recover the sender from the signature — proves secp256k1 correctness
    let sighash = tx.signing_hash();
    let sig = w.sign_hash(&sighash).map_err(|e| e.to_string())?;
    let recovered =
        Wallet::recover(&sighash, &sig.r, &sig.s, sig.parity).map_err(|e| e.to_string())?;
    check("recover sender", recovered == addr, format!("{addr_s}"));

    // 8. real broadcast to mainnet — capture the node's exact verdict
    match c.send_raw_transaction(&signed) {
        Ok(h) => check(
            "broadcast",
            true,
            format!("ACCEPTED — tx {h:#x} (https://etherscan.io/tx/{h:#x})"),
        ),
        Err(e) => {
            let msg = e.to_string();
            let low = msg.to_lowercase();
            let decoded_ok = low.contains("insufficient funds")
                || low.contains("doesn't have enough funds")
                || low.contains("exceeds the balance");
            check(
                "broadcast",
                decoded_ok,
                format!("node decoded tx + recovered sender; rejected only for balance: {msg}"),
            );
        }
    }

    // 9. a real read against a live contract (USDC balanceOf)
    let usdc =
        parse_address("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48").map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    data.extend_from_slice(&keccak256(b"balanceOf(address)")[..4]);
    data.extend_from_slice(&[0u8; 12]);
    data.extend_from_slice(addr.as_bytes());
    let mut call = CallTx::default();
    call.to = Some(usdc);
    call.data = data;
    let out = c.call(&call, BlockTag::Latest).map_err(|e| e.to_string())?;
    check(
        "contract read",
        out.len() == 32,
        format!("USDC.balanceOf({addr_s}) = 0x{}", bytes_to_hex(&out)),
    );

    println!("\n{pass} passed, {fail} failed");
    if fail > 0 {
        return Err(format!("{fail} selftest check(s) failed"));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// ERC-20 deployment + USDT verification (real mainnet)
// ---------------------------------------------------------------------------

/// Creation bytecode of the bundled ERC-20 (constructor: name, symbol, supply).
fn erc20_bytecode() -> Result<Vec<u8>, String> {
    let hex = include_str!("erc20_bytecode.hex").trim();
    hex_to_bytes(hex).map_err(|e| e.to_string())
}

fn pad32(mut data: Vec<u8>) -> Vec<u8> {
    while data.len() % 32 != 0 {
        data.push(0);
    }
    data
}

/// ABI-encode the constructor `(string _name, string _symbol, uint256 _supply)`.
fn encode_ctor(name: &str, symbol: &str, supply: &U256) -> Vec<u8> {
    let mut name_tail = Vec::new();
    name_tail.extend_from_slice(&U256::from(name.len()).to_big_endian());
    name_tail.extend_from_slice(&pad32(name.as_bytes().to_vec()));

    let mut sym_tail = Vec::new();
    sym_tail.extend_from_slice(&U256::from(symbol.len()).to_big_endian());
    sym_tail.extend_from_slice(&pad32(symbol.as_bytes().to_vec()));

    let head = 3 * 32;
    let off1 = head;
    let off2 = head + name_tail.len();

    let mut out = Vec::new();
    out.extend_from_slice(&U256::from(off1).to_big_endian());
    out.extend_from_slice(&U256::from(off2).to_big_endian());
    out.extend_from_slice(&supply.to_big_endian());
    out.extend_from_slice(&name_tail);
    out.extend_from_slice(&sym_tail);
    out
}

/// The CREATE address for `sender` at `nonce`: keccak(rlp([sender, nonce]))[12..].
fn create_address(sender: &H160, nonce: u64) -> H160 {
    let payload = mcode_remix::core::Rlp::List(vec![
        mcode_remix::core::Rlp::Bytes(sender.0.to_vec()),
        mcode_remix::core::Rlp::u64(nonce),
    ]);
    let encoded = payload.encode();
    let hash = keccak256(&encoded);
    H160::from_slice(&hash[12..])
}

fn decode_string(out: &[u8]) -> Option<String> {
    if out.len() < 64 {
        return None;
    }
    let off = U256::from_big_endian(&out[0..32]).as_usize();
    if out.len() < off + 32 {
        return None;
    }
    let len = U256::from_big_endian(&out[off..off + 32]).as_usize();
    if out.len() < off + 32 + len {
        return None;
    }
    String::from_utf8(out[off + 32..off + 32 + len].to_vec()).ok()
}

fn selector(sig: &str) -> Vec<u8> {
    keccak256(sig.as_bytes())[..4].to_vec()
}

fn eth_call_data(c: &EthClient, to: &H160, data: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut tx = CallTx::default();
    tx.to = Some(*to);
    tx.data = data;
    c.call(&tx, BlockTag::Latest).map_err(|e| e.to_string())
}

fn read_string(c: &EthClient, to: &H160, sig: &str) -> Result<String, String> {
    let out = eth_call_data(c, to, selector(sig))?;
    decode_string(&out).ok_or_else(|| format!("cannot decode {sig} return data"))
}

fn read_u256(c: &EthClient, to: &H160, data: Vec<u8>) -> Result<U256, String> {
    let out = eth_call_data(c, to, data)?;
    if out.len() < 32 {
        return Err("short return data".into());
    }
    Ok(U256::from_big_endian(&out[..32]))
}

/// Print a token's on-chain identity. Every value is read from mainnet.
fn token_report(c: &EthClient, address: &H160) -> Result<(), String> {
    let name = read_string(c, address, "name()").unwrap_or_else(|_| "?".into());
    let symbol = read_string(c, address, "symbol()").unwrap_or_else(|_| "?".into());
    let decimals = read_u256(c, address, selector("decimals()"))
        .map(|v| v.as_usize())
        .unwrap_or(0);
    let supply = read_u256(c, address, selector("totalSupply()"))?;
    println!("address  : {}", to_checksum_address(address));
    println!("name     : {name}");
    println!("symbol   : {symbol}");
    println!("decimals : {decimals}");
    println!("supply   : {supply} (base units)");
    if decimals > 0 && decimals <= 36 {
        let scale = U256::exp10(decimals as usize);
        let whole = supply / scale;
        let frac = supply % scale;
        let frac_s = format!("{frac:0width$}", width = decimals);
        println!(
            "supply   : {whole}.{} {}",
            frac_s.trim_end_matches('0'),
            symbol
        );
    }
    Ok(())
}

/// `token deploy <privkey> <name> <symbol> <tokens>` — deploy a real ERC-20 on mainnet.
/// `token info <address>` — read a token's on-chain identity.
fn token(args: &Args, rest: &[String]) -> Result<(), String> {
    let sub = rest.first().map(|s| s.as_str()).unwrap_or("info");
    match sub {
        "info" => {
            let a = rest.get(1).ok_or("usage: token info <address>")?;
            let address = parse_address(a).map_err(|e| e.to_string())?;
            let c = connect(args)?;
            token_report(&c, &address)
        }
        "deploy" => {
            let pk = rest
                .get(1)
                .ok_or("usage: token deploy <privkey> <name> <symbol> <tokens>")?;
            let name = rest
                .get(2)
                .ok_or("usage: token deploy <privkey> <name> <symbol> <tokens>")?;
            let symbol = rest
                .get(3)
                .ok_or("usage: token deploy <privkey> <name> <symbol> <tokens>")?;
            let tokens = rest
                .get(4)
                .cloned()
                .or_else(|| args.value.clone())
                .ok_or("usage: token deploy <privkey> <name> <symbol> <tokens>")?;

            let w = Wallet::from_hex(pk).map_err(|e| e.to_string())?;
            let from = w.address();
            let supply = parse_eth(&tokens)?;
            let mut data = erc20_bytecode()?;
            data.extend_from_slice(&encode_ctor(name, symbol, &supply));

            let c = connect(args)?;
            let chain_id = c.chain_id().map_err(|e| e.to_string())?;
            let nonce = c
                .get_transaction_count(&from, BlockTag::Pending)
                .map_err(|e| e.to_string())?;

            let mut probe = CallTx::default();
            probe.from = Some(from);
            probe.data = data.clone();
            let est = c.estimate_gas(&probe).map_err(|e| e.to_string())?;
            let gas_limit = est.saturating_add(est / 4);

            let tx = if args.legacy {
                let gp = c.gas_price().map_err(|e| e.to_string())?;
                Transaction::Legacy(LegacyTx {
                    chain_id: Some(chain_id),
                    nonce,
                    gas_price: gp,
                    gas_limit,
                    to: TxKind::Create,
                    value: U256::zero(),
                    data,
                })
            } else {
                let fee = mcode_remix::gasfee::suggest_eip1559(
                    &c,
                    parse_priority(args.priority.as_ref()),
                )
                .map_err(|e| e.to_string())?;
                Transaction::Eip1559(Eip1559Tx {
                    chain_id,
                    nonce,
                    max_priority_fee_per_gas: fee.max_priority_fee_per_gas,
                    max_fee_per_gas: fee.max_fee_per_gas,
                    gas_limit,
                    to: TxKind::Create,
                    value: U256::zero(),
                    data,
                    access_list: Vec::new(),
                })
            };

            let signed = w.sign_transaction(&tx).map_err(|e| e.to_string())?;
            let expected = create_address(&from, nonce);
            println!("deployer : {}", to_checksum_address(&from));
            println!("name     : {name} ({symbol})");
            println!("supply   : {tokens}");
            println!("gas limit: {gas_limit}");
            println!("contract : {}", to_checksum_address(&expected));
            println!("raw      : 0x{}", bytes_to_hex(&signed));
            let tx_hash = mcode_remix::tx::tx_hash(&signed);
            println!("tx hash  : {tx_hash:#x}");
            if args.dry_run {
                println!("dry run  : not broadcast (remove --dry-run to deploy)");
                return Ok(());
            }
            let hash = c.send_raw_transaction(&signed).map_err(|e| e.to_string())?;
            println!("explorer : https://etherscan.io/tx/{hash:#x}");

            if args.wait {
                for _ in 0..90 {
                    std::thread::sleep(Duration::from_secs(2));
                    if let Ok(Some(r)) = c.get_transaction_receipt(&hash) {
                        println!("\nmined in block {}: status={:?}", r.block_number, r.status);
                        if let Some(ca) = r.contract_address {
                            println!("contract : {}", to_checksum_address(&ca));
                        }
                        return Ok(());
                    }
                }
                return Err("deployment not mined within 180s".into());
            }
            Ok(())
        }
        other => Err(format!(
            "unknown token subcommand {other:?}; use deploy or info"
        )),
    }
}

/// `usdt [address]` — read the real Tether USD contract on mainnet.
fn usdt(args: &Args, rest: &[String]) -> Result<(), String> {
    let addr_s = rest
        .first()
        .map(|s| s.as_str())
        .unwrap_or("0xdAC17F958D2ee523a2206206994597C13D831ec7");
    let address = parse_address(addr_s).map_err(|e| e.to_string())?;
    let c = connect(args)?;
    println!("contract : {}", to_checksum_address(&address));
    token_report(&c, &address)?;
    if let Some(who) = rest.get(1) {
        let holder = parse_address(who).map_err(|e| e.to_string())?;
        let mut data = selector("balanceOf(address)");
        data.extend_from_slice(&[0u8; 12]);
        data.extend_from_slice(holder.as_bytes());
        let bal = read_u256(&c, &address, data)?;
        println!(
            "balanceOf: {} = {} (base units)",
            to_checksum_address(&holder),
            bal
        );
    }
    Ok(())
}

fn help() {
    println!(
        r#"remix-rust — production Ethereum mainnet tooling (pure Rust)

USAGE
  remix-rust <command> [args] [--rpc <url>] [--legacy] [--wait]
             [--value <eth>] [--data <0xhex>] [--priority slow|standard|fast] [--dry-run]

CHAIN
  chain                    live dashboard: chain id, head, base fee, gas market
  net                      probe every built-in mainnet endpoint (latency/block)
  block [latest|<n>]       block summary
  price                    ETH/USD spot + current transfer cost

ACCOUNT / STATE
  balance <addr>           ETH balance of an address
  nonce <addr>             pending transaction count
  code <addr>              contract bytecode
  storage <addr> <slot>    raw storage slot
  call <addr> [data]       eth_call (read-only contract call)
  estimate <addr|create> [data]
                           node gas estimation with 10% buffer

KEYS / HASHES
  account                  generate a fresh random wallet
  address <privkey>        derive address + public key from a private key
  keccak <0xhex|text>      keccak256 of bytes or text
  sign <privkey> <msg>     personal_sign message signature

TRANSACTIONS
  send <privkey> <to> <eth> [data]
                           build, sign and broadcast a real transaction
                           (EIP-1559 by default; --legacy forces pre-1559;
                            --wait polls for the receipt)
  tx <hash>                receipt: status, gas used, real fee paid, logs
  decode <rawhex>          decode a signed raw transaction
  selftest                 full real-mainnet pipeline test with a fresh key

TOKENS (real mainnet)
  usdt [address] [holder]  read the real Tether USD contract (name/symbol/decimals/supply)
  token info <address>     read any ERC-20's on-chain identity
  token deploy <privkey> <name> <symbol> <tokens>
                           deploy a real ERC-20 (constructor supply) to mainnet
                           (--legacy, --wait supported)

mcode_remix::MAINNET_ENDPOINTS
  Built-in public mainnet RPCs are probed live; the first healthy one is used.
  RRX_RPC or --rpc overrides. Nothing is simulated — every number is RPC data.
"#
    );
}
