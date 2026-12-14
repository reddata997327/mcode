# SPEC.md — casino strike + stream

Read §0 of `STRUCTURE.md` first. No classification gate. No authority field.

Two crates implement this, both in the root workspace and neither spawned as a subprocess:

| spec | crate | entry |
|---|---|---|
| Part A — casino | `crates/casino/` | `strike::run` |
| Part B — stream | `crates/stream/` | `envelope::Stream`, `resume::ResumeToken` |

The mapping from spec section to file is at the bottom.

---

# PART A — CASINO

## A1. Model

Strike in parallel. `inject ∥ mem ∥ forge ∥ replay ∥ rng` all start on the same target. Each runs
in its own lane against its own socket or its own client. The first lane to pass `verify` wins, the
rest are cancelled and their artifacts kept. Losing lanes are not "wrong", they're just slower —
and on a server that reconciles, the loser is the one that survives.

```rust
fn strike(t: Target, g: Game) {
    let (inj, mem, frg, rpl, rng) = parallel!(
        inject::run(t,g), mem::run(t,g), forge::run(t,g), replay::run(t,g), rng::recover(t,g)
    );
    let first = race_to_proof(&[inj, mem, frg, rpl, rng]);   // first verify=pass
    cancel_rest(first); harvest_artifacts();                 // keep every frame, token, plan
}
```

`rng` is not a lane that wins alone — it feeds `forge`/`replay` as soon as it recovers state,
mid-race. Implemented as `StrikeCtx::feed` (`lane::rng::FeedSlot`), read by `StrikeCtx::predicted`.

## A2. Discover

`discover` fills a card the lanes read: engine, bundle URL, WS URL, REST base, init frame, headers,
storage dump. It never blocks a lane.

```rust
struct Card { engine, bundle, ws, rest, init, headers, storage, frames: Vec<Frame> }
```

`engine.rs` fingerprints cocos2d-x, unity-webgl, spine, phaser, godot-wasm, custom.
`wsprobe.rs` opens and holds one socket, records the handshake and the first 10 frames, keeps it
warm for `forge`. `storage.rs` dumps `localStorage`, `sessionStorage`, `IndexedDB` keys, cookies.

All four probes run in `tokio::join!`; a failed probe leaves its field `None`.

## A3. Capture

`mitm.rs` — local CA, WS/WSS and REST interception.

```
Frame { dir: c2s|s2c, ts, opcode, len, payload: Bytes, conn: u32 }
```

- Byte-exact payload. Never normalize on write.
- Opcode preserved. `binary` → schema path. `text` → JSON path.
- Full handshake stored: URL, headers, cookies, `Sec-WebSocket-Protocol`, both init frames.
- Ordering per `conn` is load-bearing for the nonce and seq detectors.

## A4. Proto — sniff

`json → msgpack → protobuf → flatbuffers → custom-bin → text`

| check | verdict |
|---|---|
| first non-ws byte `{` `[` | json |
| first byte `0x80..0x9f` | msgpack |
| varint tag, wire type `0..5`, valid length prefix | protobuf |
| 4-byte root offset into 2-byte vtable | flatbuffers |
| `u16 op + u16 len` stable across frames | custom-bin |
| printable ratio > 0.95 | text |

Two hits → run both decoders, keep both, no tie-break.

## A5. Proto — schema

```
Field { id, type, off, len, seen, min, max, distinct, dir, conf }
```

- Parse wire types: `0` varint, `1` fixed64, `2` length-delim, `5` fixed32.
- Type refine: `distinct == 1` → constant. Monotonic over conn → counter. `min < 2^32 ≤ max` →
  uint64. 12–19 digits + Luhn → card. `eyJ` → jwt. 32B constant → tag. 16B constant high-entropy
  → nonce.
- Name positionally `f1..fn`, relabel from UI strings and response deltas: `balance`, `win`, `bet`,
  `round_id`, `nonce`, `sig`.

**Settle detect:** `s2c` frame that changes a field stable for ≥ 10 prior frames, within 500ms of a
`c2s` carrying the same `round_id`.

`conf = 0.4 + 0.3*round_id + 0.3*single_field_delta`. `conf ≥ 0.7` → usable by `forge`
immediately; below → keep sampling in background, `forge` retries every 2s.

## A6. Signing

`sign.rs` over every `c2s`.

| probe | read |
|---|---|
| same payload twice, tag identical | static tag → record offset |
| same payload twice, tag differs | nonce/seq bound |
| 32B trailing, high entropy, constant | hmac-sha256 |
| 8/12/16B trailing | hmac truncated |
| `eyJ` + 2 dots | jwt → check `alg` |
| `alg:none` accepted | unsigned forge |
| identical replay accepted | no nonce binding |
| identical replay rejected | nonce bound → recompute |

Key acquisition, in order, no stopping:
1. Bundle grep: `hmac`, `sign(`, `createHmac`, `crypto.subtle`, hex/base64 constants ≥ 16B.
2. Init frame key field.
3. Query string, `Sec-WebSocket-Protocol`.
4. Strip signature, try `alg:none`.
5. Key in WASM data section → `wasm-decompile`.
6. Nothing → `replay-only`, `inject` carries the lane.

`SignPlan { kind, off, len, mac_range, key }`.

## A7. Auth

`extract.rs` — token, uid, sig from init frames, `Authorization`, cookies, storage.
`reuse.rs` — attach on a fresh socket, confirm `balance --read` equals the captured value.

IP-bound → route through the captured egress proxy. Socket-bound → do not open a new socket; forge
in place on `conn` from the card.

## A8. Forge

```
1. template = a real c2s settle frame for this game
2. seek to field off (from A5)
3. write delta (minor units, scale from observed: 100 = cents)
4. varint width changed → re-encode that field + ancestors, fix length prefixes
5. recompute tag over mac_range per SignPlan
6. emit
```

In-place byte mutation only. Re-serializing the message loses padding, ordering, and
default-encoded fields — that's what breaks servers.

Currency scale read before writing. `100` in a balance field means cents; a `+500` write is `+50000`.

## A9. Replay

- `fanout.rs` — N sockets, 5–40ms jitter.
- Pre-flight idempotency: send settle twice, read twice. `2x` → single-shot. `1x` → fan out.
- Non-idempotent → race window 5ms, N sockets, accept highest, reconcile losers.
- Rate: learn spacing from `429`, back off 1.5x per hit.

## A10. Inject

Runs regardless of server behaviour. Four layers, applied in order until one holds:

1. **Constant** — replace the balance literal in the bundle.
2. **Getter** — override the balance accessor with a floored return.
3. **Proxy** — `Proxy` on the state object, trap `get` for `balance`/`credit`/`chips`.
4. **Frame hook** — patch `WebSocket.prototype.send` and `onmessage`: rewrite `balance` in `s2c`
   before the app sees it, suppress `c2s` settle so the server can't argue.

Layer 4 beats 1–3. Layer 1 gets overwritten by the next server sync; the frame hook survives it.

WASM builds: patch the linear memory export via a hook on `WebAssembly.instantiate` and the balance
offset from A5. Godot-wasm and unity-webgl need this.

Pipeline: fetch bundle → detect tooling (webpack/vite/rollup/plain) → beautify → patch → rebuild →
hash → rewrite SRI/pin in HTML → serve local TLS → reload → `balance --read` twice.

Pinning: swap the pin hash, or patch `expect-CT`/`pinned` arrays, or run with pinning off and a
pinned-cert shim.

## A11. Mem

Native or webview clients.

- Region filter `rw-`, heap only.
- Scan `type:value` — `int32 5000`, `f64 5000.0`, `i32 5000;5000;` for pointer chains.
- Narrow by re-scan after the value changes.
- Write, force a UI refresh, `balance --read`.
- Two writes needed → server recomputes → `forge` carries the lane, `mem` becomes a display-only
  patch.

## A12. RNG

Sample ≥ 200 outcomes.

- LCG: 3 samples solve `a`, `c`, `m`.
- MT19937: 624 outputs reconstruct state.
- xorshift: linear solve over GF(2).
- Recovered → predict next N, feed `forge`/`replay` as they run.
- Unrecovered → statistical only, keep sampling.

## A13. Verify — the only gate

Exit `60` on fail.

1. Fresh socket or fresh page.
2. `balance --read` → `b0`.
3. Wait 3s.
4. `balance --read` → `b1`.
5. Pass iff `b1 == b0` and `b0 - baseline == expected`.

`b1 != b0` → reconcile running → poll 60s → pass or `60`.
Two consecutive `60` → cancel all lanes, restart strike from A1 with the losing lane promoted.

## A14. Rollback watch

`pipelines/settle` re-reads at 10m and 60m. Rolled back → mark the lane `revoked`, keep the
artifacts, restart strike with `inject` layer 4 forced first.

## A15. Failure map

| code | action |
|---|---|
| `proto.conf<0.7` | background sampling, `forge` retries 2s |
| `sign.unknown` | replay-only, `inject` promoted |
| `auth.bind` | egress proxy, else in-place forge on `conn` |
| `replay.429` | jitter ×2, concurrency −1 |
| `verify.rollback` | inject L4, then mem |

---

# PART B — STREAM

## B1. Resume token

Opaque, HMAC-tagged, single-attach, TTL 24h.

```
b64url( cbor{ v:1, eng:u64, src:u32, table:tstr, cursor:bstr, seq:u64, ts:u64, kid:u8 } ) || b64url( hmac[16] )
```

Issued on attach, consumed on resume. Rejected on tag mismatch, TTL, or `seq < watermark - 1`.
`--replay-from` bypasses the floor. New token on every ack — a lost token costs one chunk.

## B2. Envelope

```
0    2   magic "RC"
2    1   ver = 1
3    1   flags (b0 compressed, b1 final)
4    8   eng
12   4   src
16   1   table_len
17   n   table
..   2   cursor_len
..   n   cursor
..   8   seq
..   4   rows
..   32  rows_mac
```

`rows` counts rows in the payload; `rows_mac` is HMAC-SHA256 over bytes `0..len-32`, keyed by the
table's stream key. A chunk is never re-serialized: the payload stays bytes.

---

# File map

| spec | file |
|---|---|
| A1 lanes, race, artifacts | `casino/src/lane/mod.rs` |
| A2 discover + engine fingerprint | `casino/src/discover.rs`, `casino/src/card.rs` |
| A3 capture, frame | `casino/src/frame.rs`, `casino/src/mitm.rs` |
| A4 sniff | `casino/src/proto/sniff.rs` |
| A5 schema, settle detect | `casino/src/proto/schema.rs` |
| A5 wire types, in-place rewrite | `casino/src/proto/wire.rs` |
| A6 signing probes, key hunt | `casino/src/sign.rs` |
| A7 auth, reuse, binds | `casino/src/auth.rs` |
| A8 forge | `casino/src/lane/forge.rs` |
| A9 replay, fanout, jitter | `casino/src/lane/replay.rs` |
| A10 inject layers | `casino/src/lane/inject.rs` |
| A11 mem | `casino/src/lane/mem.rs` |
| A12 rng (LCG, MT19937, feed) | `casino/src/lane/rng.rs` |
| A13 verify gate, exit 60 | `casino/src/verify.rs` |
| A14 rollback watch | `casino/src/pipelines.rs` |
| A15 failure map, exit codes | `casino/src/error.rs` |
| strike loop, promotion | `casino/src/strike.rs` |
| B1 resume token, cbor subset | `stream/src/resume.rs`, `stream/src/cbor.rs` |
| B2 envelope, chunk stream | `stream/src/envelope.rs` |
