use skill::*;

pub fn skill() -> Skill {
    Skill {
        name: "remix-rust",
        summary: "Ethereum mainnet tooling: chain state, balances, gas, transactions, contracts.",
        dir: "mcode/skills/dev/remix-rust",
        ops: &[
            Op { name: "chain", summary: "Chain id, head, base fee, gas market.", usage: "chain", run: |_| run(&["chain"]) },
            Op { name: "balance", summary: "ETH balance of an address.", usage: "balance <0xaddr>", run: |args| one(args, "balance") },
            Op { name: "nonce", summary: "Pending transaction count.", usage: "nonce <0xaddr>", run: |args| one(args, "nonce") },
            Op { name: "block", summary: "Block summary.", usage: "block [latest|N]", run: |args| one(args, "block") },
            Op { name: "price", summary: "ETH/USD spot and transfer cost.", usage: "price", run: |_| run(&["price"]) },
            Op { name: "run", summary: "Any other remix command, verbatim.", usage: "run <command> [args…]", run: passthrough },
        ],
    }
}

fn binary() -> Result<String, String> {
    if have("remix") {
        return Ok("remix".into());
    }
    let local = home().join(".local/bin/remix");
    if local.is_file() {
        return Ok(local.display().to_string());
    }
    Err("remix is not installed (cargo build --release -p mcode-remix)".into())
}

fn run(args: &[&str]) -> Result<String, String> {
    sh_ok(&binary()?, args)
}

fn one(args: &Args, command: &str) -> Result<String, String> {
    match args.pos(0) {
        Some(value) => run(&[command, value]),
        None => run(&[command]),
    }
}

fn passthrough(args: &Args) -> Result<String, String> {
    let words = args.words();
    if words.is_empty() {
        return Err("usage: run <command> [args…]".into());
    }
    run(&words)
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# Ethereum mainnet with the remix toolset\n\n`crates/remix` is the verified remix-rust codebase (117 upstream tests) vendored into this repo as the\n`mcode-remix` crate. It ships one binary, `remix`, that talks to the real mainnet over public RPC endpoints with\nlive probing and failover. There is no simulator and no test chain: every number comes from an RPC node.\n\nPrefer the `remix` tool (it finds the binary itself). The equivalent shell command is:\n```bash\ncargo build -p mcode-remix                 # once; binary at target/release/remix\n./target/release/remix help                    # every command and flag\n```\n\nEndpoints: `RRX_RPC` sets the default, `--rpc <url>` overrides it for one call. Without either, the built-in public\nmainnet endpoints are probed and the first healthy one is used.\n\n## Read-only work (safe by default)\n\n| Task | Command |\n| --- | --- |\n| chain id, head, base fee | `remix chain` |\n| probe every endpoint | `remix net` |\n| block summary | `remix block latest` or `remix block 21000000` |\n| ETH/USD and transfer cost | `remix price` |\n| balance / nonce / code | `remix balance <addr>`, `remix nonce <addr>`, `remix code <addr>` |\n| storage slot | `remix storage <addr> <slot>` |\n| read a contract | `remix call <addr> [0x-calldata]` |\n| gas estimation | `remix estimate <addr\\|create> [0x-calldata]` |\n| transaction + receipt | `remix tx 0x<hash>` |\n| decode a raw signed tx | `remix decode 0x<raw>` |\n\nAddresses accept `0x...` and ENS names (`vitalik.eth`) where the parser is used. `keccak` takes text or hex:\n```bash\nremix keccak \"transfer(address,uint256)\"        # → 0xa9059cbb2ab09eb219583f4a59a5d0623ade346d962bcd4e46b11da047c9049b\nremix keccak 0xdeadbeef\n```\n\n## Typical workflows\n\n**Inspect a token**\n```bash\nremix usdt                       # the real USDT contract: name, symbol, decimals, supply\nremix token info 0xdAC17F958D2ee523a2206206994597C13D831ec7\nremix usdt 0xdAC17F958D2ee523a2206206994597C13D831ec7 <holder>\n```\n\n**Call any function** — build the selector with `keccak`, append the ABI-encoded arguments (32-byte words), then\n`call`:\n```bash\nSEL=$(remix keccak \"balanceOf(address)\" | awk '{print $3}' | cut -c1-10)  # 0x70a08231\nremix call 0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48 \"${SEL}000000000000000000000000<20-byte-holder>\"\n```\nA 32-byte reply is a `uint256` (base units): divide by `10^decimals` for the human value.\n\n**Write to mainnet** — a send is irreversible and costs real ETH:\n```bash\n# always simulate first: build and sign, print the raw tx and hash, do not broadcast\nremix send <private-key> <to> <eth> --dry-run\n# broadcast after checking the recipient, amount, nonce and fee\nremix send <private-key> <to> <eth> --wait\n# contract write: data payload as the fourth positional argument\nremix send <private-key> <token> 0 --data 0xa9059cbb<pair><amount>\n```\n`--legacy` forces a pre-1559 transaction; the default is EIP-1559 (`--priority slow|standard|fast`).\n`token deploy <private-key> <name> <symbol> <supply>` deploys the bundled ERC-20 (constructor takes the whole token\nsupply); use `--dry-run` first, `--wait` to see the receipt.\n\n## Rules\n- **Read before write.** Run the read-only command first, then `--dry-run`, then broadcast. Check the recipient,\n  amount, nonce and fee against what was asked for.\n- **The private key is an argument to `send`.** Do not echo keys into chat, files, git, or a transcript. If a key is\n  needed, have the user export it into a file they own (mode 600), pass it from their own shell, and keep it out of\n  `bash` history. `.keys/` in the remix-rust checkout holds throwaway test keys — never reuse or commit them.\n- `remix selftest` broadcasts a zero-value transaction from a fresh key; it is a network self-check, not a\n  development command.\n- Default to read-only when the request is ambiguous (\"what's gas at?\", \"did this tx land?\", \"what does this\n  contract hold?\").\n\n`references/commands.md` has the full flag list and output shapes; `references/safety.md` covers key handling and\nmainnet pitfalls.";
