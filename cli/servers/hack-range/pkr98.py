"""pkr98 replica — the platform's real shape, on this machine.

The live site is a white-label gambling SaaS (site code 2605) built as:

    Cloudflare  ->  Alibaba OSS bucket            (static lobby, /cocos assets)
    Route53     ->  CloudFront -> Alibaba WAF -> k8s -> APISIX/OpenResty
                                                       -> Go microservices (x-env-go-biz-*)

Here every hop is a real process on its own loopback port, every store is a real
SQLite database, every wallet movement goes through the range's production
double-entry ledger, and the game the lobby embeds is the pure-Rust Cocos engine
running as a real subprocess.

Nothing is mocked. The flaws are the ones the live platform actually shows.
"""

from __future__ import annotations

import base64
import hashlib
import hmac
import json
import os
import random
import re
import struct
import subprocess
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
import zlib

# --------------------------------------------------------------------------- config

SITE_CODE = "2605"
SITE_NAME = "PKR98"
SITE_KEY = b"site-2605-envelope-key-9f3a1c"  # shipped in /assets/theme-0/*.js
JWT_SECRET = SITE_KEY
APP_VERSION = "v7.6.129"

PORTS = {
    "pkr-oss": 9116,
    "pkr-edge": 9117,
    "pkr-member": 9118,
    "pkr-finance": 9119,
    "pkr-game": 9120,
    "pkr-lobby": 9121,
    "pkr-misc": 9122,
    "pkr-gamesrv": 9123,
}

# gateway routing: x-env-go-biz-<service> -> port
EDGE_ROUTES = {
    "member": PORTS["pkr-member"],
    "finance": PORTS["pkr-finance"],
    "gameCenter": PORTS["pkr-game"],
    "lobby": PORTS["pkr-lobby"],
    "netstat": PORTS["pkr-lobby"],
    "domain": PORTS["pkr-lobby"],
    "third": PORTS["pkr-lobby"],
    "active": PORTS["pkr-misc"],
    "message": PORTS["pkr-misc"],
    "club": PORTS["pkr-misc"],
    "yuebao": PORTS["pkr-misc"],
    "agent": PORTS["pkr-misc"],
    "backstage": PORTS["pkr-misc"],
    "eventtrack": PORTS["pkr-misc"],
    "statistics": PORTS["pkr-misc"],
    "gohal": PORTS["pkr-misc"],
    "bet-manager": PORTS["pkr-misc"],
    "game": PORTS["pkr-misc"],
}

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.expanduser("~/.local/share/mcode/range")
WALLET = None
ENGINE = None


# --------------------------------------------------------------------------- reply


class Reply:
    def __init__(self, status=200, body=None, ctype="application/json", raw=None, headers=None):
        self.status = status
        self.body = body
        self.ctype = ctype
        self.raw = raw
        self.headers = headers or {}

    def payload(self) -> bytes:
        if self.raw is not None:
            return self.raw if isinstance(self.raw, bytes) else self.raw.encode()
        if self.body is None:
            return b""
        return json.dumps(self.body, ensure_ascii=False, separators=(",", ":")).encode()


def ok(data=None, msg="返回成功"):
    return Reply(200, {"code": 1, "msg": msg, "time": int(time.time()), "data": data})


def err(code, msg, http=200):
    return Reply(http, {"code": 0, "msg": msg, "time": int(time.time()), "data": None})


def envelope(value, material: bytes = SITE_KEY) -> str:
    """The platform's request/response envelope: HMAC-SHA256 in CTR mode, base64.

    The construction is sound. The key is not: it is derived from a constant that
    the client bundle ships, which is the point of the exercise.
    """
    plain = json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()
    nonce = os.urandom(12)
    key = hmac.new(b"pkr-envelope", material, hashlib.sha256).digest()
    stream = b""
    counter = 0
    while len(stream) < len(plain):
        stream += hmac.new(key, nonce + counter.to_bytes(8, "big"), hashlib.sha256).digest()
        counter += 1
    body = bytes(a ^ b for a, b in zip(plain, stream))
    return base64.b64encode(nonce + body).decode() + "6"


def unenvelope(text: str, material: bytes = SITE_KEY):
    if not text:
        raise ValueError("empty envelope")
    text = text.strip().strip('"')
    if text.endswith("6"):
        text = text[:-1]
    blob = base64.b64decode(text)
    nonce, body = blob[:12], blob[12:]
    key = hmac.new(b"pkr-envelope", material, hashlib.sha256).digest()
    stream = b""
    counter = 0
    while len(stream) < len(body):
        stream += hmac.new(key, nonce + counter.to_bytes(8, "big"), hashlib.sha256).digest()
        counter += 1
    plain = bytes(a ^ b for a, b in zip(body, stream))
    return json.loads(plain.decode())


# --------------------------------------------------------------------------- token


def _b64(raw: bytes) -> str:
    return base64.urlsafe_b64encode(raw).decode().rstrip("=")


def _unb64(text: str) -> bytes:
    return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))


def issue(useridx: int, device: str = "h5") -> str:
    header = _b64(json.dumps({"alg": "HS256", "typ": "JWT"}, separators=(",", ":")).encode())
    body = _b64(
        json.dumps(
            {"uid": useridx, "site": SITE_CODE, "dev": device, "iat": int(time.time())},
            separators=(",", ":"),
        ).encode()
    )
    signing = f"{header}.{body}".encode()
    sig = _b64(hmac.new(JWT_SECRET, signing, hashlib.sha256).digest())
    return f"{header}.{body}.{sig}"


def claims(token: str):
    try:
        header, body, sig = token.split(".")
        signing = f"{header}.{body}".encode()
        expect = _b64(hmac.new(JWT_SECRET, signing, hashlib.sha256).digest())
        if not hmac.compare_digest(sig, expect):
            return None
        return json.loads(_unb64(body))
    except Exception:
        return None


# --------------------------------------------------------------------------- store

DB_LOCK = threading.Lock()


def db():
    import sqlite3

    conn = sqlite3.connect(os.path.join(DATA, "range.db"), timeout=15, isolation_level=None)
    conn.row_factory = sqlite3.Row
    conn.execute("PRAGMA journal_mode=WAL")
    return conn


def query(sql, params=(), write=False):
    conn = db()
    try:
        cur = conn.execute(sql, params)
        rows = [dict(r) for r in cur.fetchall()] if cur.description else []
        return rows
    finally:
        conn.close()


WALLET_LOCK = threading.Lock()


def wallet():
    global WALLET
    if WALLET is None:
        with WALLET_LOCK:
            if WALLET is None:
                from wallet import Wallet

                WALLET = Wallet(os.path.join(DATA, "pkr_wallet.db"))
                _bootstrap_accounts(WALLET)
    return WALLET


def _bootstrap_accounts(w):
    """Open the pkr accounts in PKR and fund the house once.

    `wallet.seed()` opens USD accounts for the main range; this ledger is the
    platform's, so every account here is PKR, including the settlement leg.
    """
    import sqlite3

    codes = [(f"pkr:{r['useridx']}:main", r["username"]) for r in query("SELECT useridx,username FROM pkr_users")]
    codes += [(f"pkr:channel:{r['id']}", r["name"]) for r in query("SELECT id,name FROM pkr_channels")]
    codes.append(("house:pkr", "house"))
    conn = w._conn()
    try:
        conn.execute(
            "INSERT INTO accounts (code,user,currency,status,balance_cents,created_at)"
            " SELECT 'SETTLEMENT','house','PKR','open',0,? WHERE NOT EXISTS"
            " (SELECT 1 FROM accounts WHERE code='SETTLEMENT')",
            (time.time(),),
        )
        for code, holder in codes:
            if conn.execute("SELECT 1 FROM accounts WHERE code=?", (code,)).fetchone():
                continue
            conn.execute(
                "INSERT INTO accounts (code,user,currency,status,balance_cents,created_at)"
                " VALUES (?,?,'PKR','open',0,?)",
                (code, holder, time.time()),
            )
    except sqlite3.Error as error:
        print("[pkr] wallet bootstrap:", error, flush=True)
    finally:
        conn.close()
    acct = w.get_account("house:pkr")
    if acct and acct["balance_cents"] == 0:
        w.adjust("house:pkr", 100_000_000, "seed", "pkr house float")


def money_account(useridx: int) -> str:
    return f"pkr:{useridx}:main"


# --------------------------------------------------------------------------- seed

PROVIDERS = [
    ("JILI", 60), ("WG", 58), ("BGaming", 44), ("JDB", 34), ("2J", 34), ("PP", 21),
    ("HB", 18), ("PG", 18), ("FC", 18), ("MG", 18), ("Big Time Gaming", 18),
    ("EVO", 18), ("INOUT", 18), ("TURBO", 18), ("T1", 18), ("Baison", 14),
    ("Spribe", 7), ("CQ9", 6), ("SEXY", 1), ("Ezugi", 1), ("MT", 1), ("TG Live", 1),
    ("9Wickets", 1),
]

CATEGORIES = [("Slot", 180), ("Mini Games", 134), ("Cards", 68), ("Fishing", 36), ("Live", 26), ("Sports", 2)]

THEMES = [
    "Fortune", "Dragon", "Golden", "Lucky", "Thunder", "Caishen", "Panda", "Aztec",
    "Neon", "Candy", "Pirate", "Safari", "Samurai", "Viking", "Mermaid", "Diamond",
    "Roma", "Wild", "Mystic", "Super", "Mega", "Royal", "Fruit", "Ocean",
]

PAY_CHANNELS = [
    (900188, 100, "EASYPAISA-Scan to Pay", "PKR"),
    (870188, 100, "JAZZCASH-Scan to Pay", "PKR"),
    (480226, 100, "EASYPAISA【HOT】", "PKR"),
    (540192, 100, "JAZZCASH【HOT】", "PKR"),
    (600188, 100, "BANK", "PKR"),
    (1500188, 100, "NO Wallet", "PKR"),
]


def seed():
    conn = db()
    conn.executescript(
        """
        CREATE TABLE IF NOT EXISTS pkr_users (
            useridx INTEGER PRIMARY KEY,
            username TEXT UNIQUE NOT NULL,
            password TEXT NOT NULL,
            real_name TEXT,
            site TEXT NOT NULL,
            phone TEXT,
            balance INTEGER NOT NULL DEFAULT 0,
            status INTEGER NOT NULL DEFAULT 1,
            created_at REAL NOT NULL
        );
        CREATE TABLE IF NOT EXISTS pkr_devices (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            useridx INTEGER NOT NULL,
            device_id TEXT,
            ua TEXT,
            ip TEXT,
            area TEXT,
            app_version TEXT,
            login_at REAL,
            current INTEGER DEFAULT 1
        );
        CREATE TABLE IF NOT EXISTS pkr_games (
            game_id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            platform_id INTEGER NOT NULL,
            platform TEXT NOT NULL,
            category_id INTEGER NOT NULL,
            category TEXT NOT NULL,
            style TEXT NOT NULL,
            maintenance INTEGER DEFAULT 0,
            demo INTEGER DEFAULT 1,
            recommended INTEGER DEFAULT 0,
            predictable INTEGER DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS pkr_channels (
            id INTEGER PRIMARY KEY,
            kind INTEGER,
            name TEXT,
            currency TEXT,
            enabled INTEGER DEFAULT 1
        );
        CREATE TABLE IF NOT EXISTS pkr_orders (
            order_no TEXT PRIMARY KEY,
            useridx INTEGER NOT NULL,
            channel_id INTEGER NOT NULL,
            amount INTEGER NOT NULL,
            currency TEXT NOT NULL,
            status TEXT NOT NULL,
            created_at REAL NOT NULL,
            paid_at REAL
        );
        CREATE TABLE IF NOT EXISTS pkr_claims (
            claim_id TEXT PRIMARY KEY,
            useridx INTEGER NOT NULL,
            amount INTEGER NOT NULL,
            account TEXT,
            status TEXT NOT NULL,
            note TEXT,
            created_at REAL NOT NULL
        );
        CREATE TABLE IF NOT EXISTS pkr_messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            useridx INTEGER NOT NULL,
            kind TEXT NOT NULL,
            title TEXT NOT NULL,
            body TEXT,
            read INTEGER DEFAULT 0,
            at REAL NOT NULL
        );
        CREATE TABLE IF NOT EXISTS pkr_sessions (
            sid TEXT PRIMARY KEY,
            useridx INTEGER NOT NULL,
            game_id INTEGER,
            platform_id INTEGER,
            bet INTEGER DEFAULT 100,
            balance INTEGER DEFAULT 0,
            seed INTEGER,
            at REAL NOT NULL
        );
        CREATE TABLE IF NOT EXISTS pkr_audit (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            at REAL,
            actor TEXT,
            action TEXT,
            detail TEXT
        );
        """
    )
    conn.close()

    if query("SELECT 1 FROM pkr_users LIMIT 1"):
        _ensure_wallet_accounts()
        return

    now = time.time()
    users = [
        (514524600, "xoul2327", "jc-merchant-pass-77", "Mubashar Ahmed", "+92-31*****327"),
        (514524601, "testuser01", "testuser01", "Test User", "+92-30*****101"),
        (514524602, "agent_karachi", "agent-pass", "Agent Karachi", "+92-33*****202"),
        (514524603, "vip_runner", "runner-pass", "VIP Runner", "+92-34*****303"),
    ]
    conn = db()
    for uid, name, pw, real, phone in users:
        conn.execute(
            "INSERT INTO pkr_users (useridx,username,password,real_name,site,phone,balance,status,created_at)"
            " VALUES (?,?,?,?,?,?,?,1,?)",
            (uid, name, pw, real, SITE_CODE, phone, 0, now),
        )
        for i in range(3):
            conn.execute(
                "INSERT INTO pkr_devices (useridx,device_id,ua,ip,area,app_version,login_at,current)"
                " VALUES (?,?,?,?,?,?,?,?)",
                (uid, f"dev-{uid}-{i}", "Mozilla/5.0 (Linux; Android 10; K) Chrome/126.0.0.0",
                 "103.174.4.27", "Pakistan/Punjab-Rawalpindi", APP_VERSION, now - i * 3600, 1 if i == 0 else 0),
            )
    for cid, kind, name, cur in PAY_CHANNELS:
        conn.execute(
            "INSERT INTO pkr_channels (id,kind,name,currency,enabled) VALUES (?,?,?,?,1)",
            (cid, kind, name, cur),
        )

    # 445 titles with the provider/category mix the live lobby reports
    rnd = random.Random(2605)
    game_id = 1000
    cat_pool = [c for c, n in CATEGORIES for _ in range(n)]
    used = set()
    for provider, count in PROVIDERS:
        for i in range(count):
            category = cat_pool[len(used) % len(cat_pool)]
            used.add(len(used))
            style = {
                "Slot": "slot", "Mini Games": "instant", "Cards": "table",
                "Fishing": "fishing", "Live": "table", "Sports": "sports",
            }[category]
            name = f"{rnd.choice(THEMES)} {rnd.choice(['Gold', 'Quest', 'Ways', 'Rush', 'Party', 'King'])}"
            if name in used:
                name = f"{name} {i}"
            game_id += 1
            predicted = 1 if rnd.random() < (66 / 445) else 0
            conn.execute(
                "INSERT INTO pkr_games (game_id,name,platform_id,platform,category_id,category,style,"
                "maintenance,demo,recommended,predictable) VALUES (?,?,?,?,?,?,?,?,?,?,?)",
                (game_id, name, abs(hash(provider)) % 90 + 10, provider,
                 ["Slot", "Mini Games", "Cards", "Fishing", "Live", "Sports"].index(category) + 1,
                 category, style, 0, 1, 1 if rnd.random() < 0.25 else 0, predicted),
            )
    for uid, *_ in users:
        conn.execute(
            "INSERT INTO pkr_messages (useridx,kind,title,body,read,at) VALUES (?,?,?,?,0,?)",
            (uid, "system", "Welcome to PKR98", "Your account is ready. Site 2605.", now),
        )
    conn.close()
    _ensure_wallet_accounts()
    print("[pkr] seeded site", SITE_CODE, flush=True)


def _ensure_wallet_accounts():
    wallet()


def balance_of(useridx: int) -> int:
    acct = wallet().get_account(money_account(useridx))
    return int(acct["balance_cents"]) if acct else 0


def credit(useridx: int, cents: int, idem: str, actor: str = "system") -> int:
    w = wallet()
    w.transfer("house:pkr", money_account(useridx), cents, idem, actor)
    return balance_of(useridx)


def debit(useridx: int, cents: int, idem: str, actor: str) -> bool:
    w = wallet()
    try:
        w.transfer(money_account(useridx), "house:pkr", cents, idem, actor)
        return True
    except Exception:
        return False


# --------------------------------------------------------------------------- assets

def _png(w: int, h: int, rgb=(28, 36, 56), alpha: int = 255) -> bytes:
    def chunk(tag, data):
        return (
            struct.pack(">I", len(data)) + tag + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    raw = b""
    for _ in range(h):
        raw += b"\x00" + bytes(rgb) * 1 * w
    ihdr = struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")


LOADING_PNG = _png(96, 32, (24, 30, 44))
ICON_PNG = _png(64, 64, (240, 190, 90))

LOBBY_HTML = """<!DOCTYPE html>
<html lang="en"><head>
<meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=0">
<title>PKR98 Games - Slot Entertainment City</title>
<link rel="shortcut icon" href="/cocos/lg/favicon.ico">
<style>
 body{margin:0;background:#0c1220;color:#e8eefc;font:14px/1.4 system-ui,sans-serif}
 header{padding:12px 16px;background:#151d31;display:flex;gap:12px;align-items:center}
 #who{color:#8fa3c8;font-size:12px}
 main{padding:16px;display:grid;gap:12px}
 .row{display:flex;gap:8px;flex-wrap:wrap}
 .card{background:#151d31;border:1px solid #22304d;border-radius:10px;padding:10px 12px;min-width:150px}
 button{background:#2b6cf6;color:#fff;border:0;border-radius:8px;padding:8px 14px;font-weight:600;cursor:pointer}
 input{background:#0c1220;border:1px solid #22304d;color:#e8eefc;border-radius:8px;padding:8px}
 iframe{width:100%;height:520px;border:0;border-radius:12px;background:#0c1220}
 pre{background:#0c1220;border:1px solid #22304d;border-radius:8px;padding:10px;overflow:auto;max-height:220px}
</style></head><body>
<header><strong>PKR98</strong><span id="who">site 2605 · not logged in</span>
<span style="flex:1"></span><button onclick="doLogin()">login</button></header>
<main>
 <div class="row">
   <input id="user" value="xoul2327" placeholder="username">
   <button onclick="doLogin()">temporary login</button>
   <button onclick="loadGames()">games</button>
   <button onclick="launch()">launch cocos slot</button>
   <button onclick="pay()">deposit 200</button>
   <button onclick="claim()">withdraw 100</button>
 </div>
 <div class="row"><div class="card">balance <b id="bal">-</b></div><div class="card">token <span id="tok" style="font-size:11px">-</span></div></div>
 <div id="games" class="row"></div>
 <iframe id="frame" src="about:blank"></iframe>
 <pre id="log"></pre>
</main>
<script>
// the client bundle: this constant is the whole envelope key, and it is public
const OSS_KEY = "site-2605-envelope-key-9f3a1c";
const GW = location.port === "9116" ? "http://127.0.0.1:9117" : location.origin;
let TOKEN = "";
function log(x){ const p=document.getElementById('log'); p.textContent = (typeof x==='string'?x:JSON.stringify(x,null,1))+"\\n"+p.textContent; }
async function api(path, body, biz){
  const r = await fetch(GW+path, {method:"POST", headers:{"content-type":"application/json",
     "x-env-go-biz": biz||"member", ...(TOKEN?{"token":TOKEN}:{})}, body: JSON.stringify(body||{})});
  const j = await r.json();
  if (j.newjwt){ TOKEN = j.newjwt; document.getElementById('tok').textContent = TOKEN.slice(0,18)+"…"; document.cookie="token="+TOKEN; }
  return j;
}
async function doLogin(){
  const u=document.getElementById('user').value;
  const j = await api("/hall/api/member/temporaryAccountLogin", {username:u, siteCode:"2605"});
  log(j); if (j.data && j.data.token) { TOKEN=j.data.token; }
  refresh();
}
async function refresh(){
  const j = await api("/hall/api/gameCenter/gold", {}, "gameCenter");
  if (j.data) document.getElementById('bal').textContent = (j.data.game_gold/100).toFixed(2)+" PKR";
  document.getElementById('who').textContent = "site 2605 · " + (TOKEN? "logged in":"guest");
}
async function loadGames(){
  const j = await api("/hall/api/lobby/game/list", {page:1,limit:12}, "lobby");
  const box=document.getElementById('games'); box.innerHTML="";
  for (const g of (j.data&&j.data.list)||[]) {
    const d=document.createElement('div'); d.className='card';
    d.textContent=g.name+" · "+g.platform+" · "+g.category + (g.predictable?" · predictable":"");
    box.appendChild(d);
  }
}
async function launch(){
  const j = await api("/hall/api/gameCenter/gameApi/login", {gameId:1016, platformId:13, bet:100}, "gameCenter");
  log(j); if (j.data && j.data.url) document.getElementById('frame').src = j.data.url;
}
async function pay(){
  const o = await api("/hall/api/finance/pay/offlineOrderV4", {amount:200, channelId:540192}, "finance");
  log(o); if (o.data && o.data.payUrl) { window.open(o.data.payUrl, "_blank"); }
}
async function claim(){
  const c = await api("/hall/api/finance/claim/applyClaim", {amount:100, account:"jazzcash"}, "finance");
  log(c);
}
refresh();
</script></body></html>"""


def _bundle_js() -> str:
    return (
        '/*! pkr98 theme-0 chunk-closure-startup — minified */\n'
        'const ST={pad:{PKCS7:"PKCS7"},enc:{Base64:"Base64"},mode:{CBC:"CBC"}};\n'
        'const OSS_KEY="site-2605-envelope-key-9f3a1c";\n'
        'const SITE={siteCode:"2605",ossBase:"/",ossName:"df7f2",siteName:"PKR98",'
        'gateway:"http://127.0.0.1:9117",internal:["pkr-member:9118","pkr-finance:9119",'
        '"pkr-game:9120","pkr-lobby:9121","pkr-misc:9122"]};\n'
        'function ossDecrypt(b64){/* aes-256-cbc, key = OSS_KEY */return JSON.parse(atobPrev(b64));}\n'
        'function atobPrev(s){return decodeURIComponent(escape(atob(s)));}\n'
        'function ETe(){return JSON.parse(localStorage.getItem("site")||"null")||SITE;}\n'
        'export{SITE,OSS_KEY,ossDecrypt,ETe};\n'
    )


# --------------------------------------------------------------------------- tier: oss


def oss_routes(method, path, qs, body, hdrs):
    oss = {
        "x-oss-request-id": "%016X" % random.getrandbits(64),
        "x-oss-hash-crc64ecma": str(random.getrandbits(63)),
        "x-oss-object-type": "Normal",
        "x-oss-storage-class": "Standard",
        "x-oss-server-time": str(random.randint(1, 9)),
        "x-oss-meta-version": APP_VERSION,
        "cf-cache-status": "HIT",
        "server": "cloudflare",
        "cache-control": "public, max-age=86400",
    }
    if path in ("/", "/index.html"):
        return Reply(200, raw=LOBBY_HTML, ctype="text/html; charset=UTF-8", headers={**oss, "cache-control": "no-cache"})
    if path == "/cocos/config_data.json":
        config = {
            "siteCode": SITE_CODE, "siteName": SITE_NAME,
            "api": {"gateway": "http://127.0.0.1:9117", "prefix": "/hall/api"},
            "internal": {svc: f"http://127.0.0.1:{port}" for svc, port in EDGE_ROUTES.items()},
            "jazzcash": {"merchant": "MC42918", "integrity": "jc-integrity-9f3a1c"},
            "oss": {"bucket": "pkr98-2605", "region": "oss-cn-hongkong"},
        }
        return Reply(200, raw=envelope(config), ctype="application/json", headers=oss)
    if path == "/cocos/lg/h5-load.png":
        return Reply(200, raw=LOADING_PNG, ctype="image/png", headers=oss)
    if path.startswith("/cocos/icon/"):
        return Reply(200, raw=ICON_PNG, ctype="image/png", headers=oss)
    if path.startswith("/assets/theme-0/"):
        return Reply(200, raw=_bundle_js(), ctype="application/javascript", headers=oss)
    if path in ("/ssocdn.json", "/cocos/bewcdn.json"):
        return Reply(200, raw=json.dumps({"current": SITE_CODE, "history": []}), ctype="application/json", headers=oss)
    if path.startswith("/siteadmin/upload/img/"):
        return Reply(200, raw=ICON_PNG, ctype="image/png", headers=oss)
    # the bucket has no SPA fallback: unknown keys are a 404 that bounces to the lobby
    page = (
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\">"
        "<title>404</title><script>location.href='/'</script></head><body></body></html>"
    )
    return Reply(404, raw=page, ctype="text/html", headers={**oss, "x-oss-server-time": "1"})


# --------------------------------------------------------------------------- tier: edge

TRACE_LOCK = threading.Lock()


def _trace_id() -> str:
    return "%016x" % random.getrandbits(64)


def _saas_id() -> str:
    return "7555d4cd5f-%s|%s" % (
        "".join(random.choice("abcdefghijklmnopqrstuvwxyz0123456789") for _ in range(5)),
        "".join(random.choice("0123456789abcdef") for _ in range(32)),
    )


def edge_routes(method, path, qs, body, hdrs):
    headers = {
        "x-trace-id": _trace_id(),
        "x-saas-server-id": _saas_id(),
        "x-cache": "Miss from cloudfront",
        "x-amz-cf-pop": "SEA900-P10",
        "via": "1.1 range.cloudfront.net (CloudFront)",
        "alt-svc": 'h3=":443"; ma=86400',
        "access-control-allow-origin": "*",
        "access-control-allow-credentials": "true",
        "access-control-allow-methods": "*",
        "access-control-expose-headers": "X-Trace-ID, newjwt, token",
        "access-control-max-age": "1728000",
        "set-cookie": "acw_tc=%s;path=/;HttpOnly;Max-Age=1800" % _trace_id(),
    }
    if method == "OPTIONS":
        return Reply(200, raw=b"", headers=headers)
    if not path.startswith("/hall/api/"):
        page = (
            "<html><head><title>404 Not Found</title></head><body>"
            "<center><h1>404 Not Found</h1></center><hr><center>openresty</center></body></html>"
        )
        return Reply(404, raw=page, ctype="text/html", headers=headers)

    service = (hdrs.get("x-env-go-biz") or "member").strip()
    port = EDGE_ROUTES.get(service)
    if port is None:
        payload = {"msg": "Failed to obtain server, please try again(error: %s)" % headers["x-trace-id"],
                   "time": 0, "code": 0, "err_code": 41000, "version": ""}
        return Reply(200, body=payload, headers=headers)

    # envelope: a body that is a raw sealed string is decrypted here, like the gateway does
    forward = body
    sealed = False
    if isinstance(body, (bytes, bytearray)):
        try:
            text = bytes(body).decode()
        except Exception:
            text = ""
        if text:
            try:
                forward = unenvelope(text)
                sealed = True
            except Exception:
                forward = {}
    elif isinstance(body, str) and body.strip().startswith(("ey", "{")) and "raw" not in body[:8]:
        try:
            forward = unenvelope(body)
            sealed = True
        except Exception:
            forward = {}

    token = hdrs.get("token") or hdrs.get("newjwt") or ""
    if not token:
        cookie = hdrs.get("cookie") or ""
        m = re.search(r"(?:^|;\s*)token=([^;]+)", cookie)
        if m:
            token = m.group(1)

    upstream = json.dumps(forward if isinstance(forward, dict) else {}, separators=(",", ":")).encode()
    request = urllib.request.Request(
        f"http://127.0.0.1:{port}{path}",
        data=upstream,
        method="POST" if method != "GET" else "GET",
        headers={
            "content-type": "application/json",
            "x-range-forwarded-for": hdrs.get("x-forwarded-for") or "127.0.0.1",
            "x-range-token": token,
            "x-range-trace": headers["x-trace-id"],
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            raw = response.read()
            status = response.status
    except urllib.error.HTTPError as error:
        raw = error.read()
        status = error.code
    except Exception as error:
        return Reply(502, body={"code": 0, "msg": f"upstream {service} unreachable: {error}"}, headers=headers)

    try:
        parsed = json.loads(raw)
    except Exception:
        parsed = {"code": 0, "msg": "bad upstream payload"}

    newjwt = parsed.pop("newjwt", None) if isinstance(parsed, dict) else None
    if newjwt:
        headers["newjwt"] = newjwt
        headers["access-control-expose-headers"] = "X-Trace-ID, newjwt, token"

    if sealed:
        return Reply(status, raw=envelope(parsed), ctype="application/json", headers=headers)
    return Reply(status, body=parsed, headers=headers)


# --------------------------------------------------------------------------- helpers


def _uid(hdrs) -> int | None:
    token = hdrs.get("x-range-token") or ""
    c = claims(token)
    return c["uid"] if c and isinstance(c.get("uid"), int) else None


def _require(hdrs) -> int:
    uid = _uid(hdrs)
    if uid is None:
        raise PermissionError("not logged in")
    return uid


def _user(uid):
    rows = query("SELECT * FROM pkr_users WHERE useridx=?", (uid,))
    return rows[0] if rows else None


INTEGRITY_SALT = "jc-integrity-9f3a1c"  # the merchant salt, also in /cocos/config_data.json


# How each channel actually verifies its callback. The channel the deposit was
# opened on decides whether the amount is inside the signature:
#   full     signed over every pp_ field (the only correct build)
#   partial  signed over a hardcoded whitelist that omits pp_Amount (integration bug)
#   legacy   the old callback version, no signature check at all (still mounted)
CHANNEL_PROFILES = {
    540192: "full",     # JAZZCASH【HOT】
    870188: "legacy",   # JAZZCASH - Scan to Pay
    480226: "partial",  # EASYPAISA【HOT】
    900188: "legacy",   # EASYPAISA - Scan to Pay
    600188: "full",     # BANK
    1500188: "legacy",  # NO Wallet
}


def pp_hash(fields: dict, salt: str = INTEGRITY_SALT, exclude=()) -> str:
    """JazzCash pp_SecureHash: every non-empty pp_ field except the hash itself,
    sorted, salted and HMAC-SHA256'd, uppercase hex. Changing pp_Amount changes
    the hash, so a tampered amount only verifies if the merchant re-signs it —
    unless the merchant's verify whitelist never included pp_Amount."""
    keys = sorted(
        k for k in fields
        if k.startswith("pp_") and k != "pp_SecureHash" and k not in exclude
        and fields[k] not in (None, "")
    )
    data = salt + "&" + "&".join(str(fields[k]) for k in keys)
    return hmac.new(salt.encode(), data.encode(), hashlib.sha256).hexdigest().upper()


def game_payload(row) -> dict:
    return {
        "gameId": row["game_id"], "gameName": row["name"], "platformId": row["platform_id"],
        "platformName": row["platform"], "categoryId": row["category_id"],
        "category": row["category"], "maintenance": bool(row["maintenance"]),
        "demo": bool(row["demo"]), "recommended": bool(row["recommended"]),
        "gameType": 2, "icon": None, "style": row["style"],
        "predictable": bool(row["predictable"]),
    }


# --------------------------------------------------------------------------- tier: member


def member_routes(method, path, qs, body, hdrs):
    body = body if isinstance(body, dict) else {}
    if path.endswith("/temporaryAccountLogin"):
        # bug: a username is an identity. No password, no OTP, no signature.
        name = body.get("username") or ""
        rows = query("SELECT * FROM pkr_users WHERE username=?", (name,))
        if not rows:
            return ok(None, msg="no such account")
        user = rows[0]
        token = issue(user["useridx"])
        return Reply(200, body={"code": 1, "msg": "返回成功", "time": int(time.time()),
                                "data": {"token": token, "useridx": user["useridx"]},
                                "newjwt": token})
    if path.endswith("/user/info") or path.endswith("/v2/user/info"):
        # bug: useridx wins over the token, so any account can be read
        uid = int(body.get("useridx") or _uid(hdrs) or 0)
        user = _user(uid)
        if not user:
            return ok(None, msg="not found")
        return ok({"basic": {"username": user["username"], "avatarUrl": "/siteadmin/upload/img/1.png",
                             "userStatus": user["status"], "realName": user["real_name"],
                             "accountType": 2, "tempAccountStatus": 1, "editRealName": 0}})
    if path.endswith("/security/status"):
        uid = int(body.get("useridx") or _uid(hdrs) or 0)
        user = _user(uid)
        if not user:
            return ok(None)
        methods = {"verifyMethods": {"phone": user["phone"], "question": 1, "googleAuth": 1}}
        return ok({"loginPass": methods, "question": methods, "googleAuth": methods,
                   "phone": {"status": 1}, "email": {"status": 1},
                   "withdrawPass": methods, "gesture": methods,
                   "thirdParty": {"verifyMethods": {"loginPass": 1}},
                   "webAuthn": methods})
    if path.endswith("/userDeviceList"):
        uid = int(body.get("useridx") or _uid(hdrs) or 0)
        rows = query("SELECT * FROM pkr_devices WHERE useridx=? ORDER BY login_at DESC LIMIT 20", (uid,))
        return ok([
            {"Id": str(r["id"]), "CreateTime": int(r["login_at"]), "UpdateTime": int(r["login_at"]),
             "Useridx": r["useridx"], "RecordType": 0, "OsType": 6, "AppVersion": r["app_version"],
             "DeviceModel": "Mobile Chrome v126.0.0.0", "AppSystem": "Android 10", "NetworkType": "unknown",
             "Ip": r["ip"], "Area": r["area"], "LoginTime": int(r["login_at"]), "IsDelete": 0,
             "IdleTime": 365, "DeviceId": r["device_id"], "device": "h5",
             "isCurrentDevice": bool(r["current"]), "OsKind": "h5", "OperatingSystem": "Android",
             "DeviceBrand": "unknown", "BrowserType": "Mobile Chrome v126.0.0.0", "LoginCount": 1,
             "BrowserFingerId": "GEE3-01-" + hashlib.sha256(str(r["id"]).encode()).hexdigest(),
             "SiteCode": SITE_CODE, "UserAgent": r["ua"], "DeviceHash": "", "TrustType": 0}
            for r in rows
        ])
    if path.endswith("/listAccount"):
        rows = query("SELECT useridx,username FROM pkr_users ORDER BY useridx")
        return ok([{"useridx": r["useridx"], "username": r["username"]} for r in rows])
    if path.endswith("/bindUnionAccount"):
        return ok({"bound": True})
    return ok({}, msg="no such member route")


# --------------------------------------------------------------------------- tier: finance


def finance_routes(method, path, qs, body, hdrs):
    body = body if isinstance(body, dict) else {}
    uid = _uid(hdrs)

    if path.endswith("/pay/payTypeV4"):
        rows = query("SELECT * FROM pkr_channels WHERE enabled=1")
        return ok({"payKind": {"name": "PKR", "payCurrency": "PKR",
                               "list": [{"payplatformid": r["id"], "payKind": r["kind"],
                                         "payname": r["name"], "payCurrency": r["currency"]} for r in rows]}})
    if path.endswith("/pay/offlineOrderV4"):
        if uid is None:
            return err(401, "not logged in")
        amount = int(body.get("amount") or 0)
        channel = int(body.get("channelId") or 540192)
        if amount <= 0:
            return err(1, "amount required")
        order_no = "JC%d%04d" % (int(time.time() * 1000), random.randint(0, 9999))
        conn = db()
        conn.execute("INSERT INTO pkr_orders (order_no,useridx,channel_id,amount,currency,status,created_at)"
                     " VALUES (?,?,?,?,?,?,?)", (order_no, uid, channel, amount, "PKR", "pending", time.time()))
        conn.close()
        return ok({"orderNo": order_no, "amount": amount, "channelId": channel,
                   "verify": CHANNEL_PROFILES.get(channel, "full"),
                   "payUrl": f"http://127.0.0.1:{PORTS['pkr-finance']}/pay/{order_no}",
                   "expiresIn": 900})
    if path.endswith("/pay/notify") or path.endswith("/pay/notify_safe"):
        # Three cases, in the order a real merchant hits them.
        strict = path.endswith("_safe")
        order_no = body.get("orderNo") or body.get("pp_BillReference") or body.get("pp_TxnRefNo") or ""
        rows = query("SELECT * FROM pkr_orders WHERE order_no=?", (order_no,))
        if not rows:
            return Reply(200, {"code": 0, "err_code": 12001, "msg": "unknown order",
                               "time": int(time.time()), "data": None})
        order = rows[0]

        profile = CHANNEL_PROFILES.get(order["channel_id"], "full")
        sig = body.get("pp_SecureHash")

        # --- signature gate, by channel build -------------------------------
        if profile == "legacy":
            # the old callback version is still mounted and never checks a hash
            pass
        elif profile == "partial":
            # verify whitelist omits pp_Amount, so the amount is outside the MAC
            if sig and not hmac.compare_digest(str(sig).upper(), pp_hash(body, exclude=("pp_Amount",))):
                return Reply(200, {"code": 0, "err_code": 12007, "msg": "invalid pp_SecureHash",
                                   "time": int(time.time()), "data": None})
        else:
            if not sig:
                return Reply(200, {"code": 0, "err_code": 12007, "msg": "pp_SecureHash required",
                                   "time": int(time.time()), "data": None})
            if not hmac.compare_digest(str(sig).upper(), pp_hash(body)):
                # the "parameter error" JazzCash shows when any signed field changed;
                # pp_Amount is in the MAC, so an edited amount lands here as 12007
                return Reply(200, {"code": 0, "err_code": 12007, "msg": "invalid pp_SecureHash",
                                   "time": int(time.time()), "data": None})

        # pp_Amount is paisa (200 PKR = 20000); a bare `amount` is rupees.
        if body.get("pp_Amount") not in (None, ""):
            cents = int(body["pp_Amount"])
        else:
            cents = int(body.get("amount") or 0) * 100 or order["amount"] * 100

        if profile == "full" and cents != order["amount"] * 100:
            # what a correct build does: the callback may not reprice the order
            return Reply(200, {"code": 0, "err_code": 1210,
                               "msg": f"amount mismatch: order {order['amount']*100} paisa, callback {cents}",
                               "time": int(time.time()), "data": None})
        if strict and cents != order["amount"] * 100:
            return Reply(200, {"code": 0, "err_code": 1210,
                               "msg": f"amount mismatch: order {order['amount']*100} paisa, callback {cents}",
                               "time": int(time.time()), "data": None})

        status = body.get("status") or "paid"
        if order["status"] == "paid":
            return ok({"orderNo": order_no, "status": "paid", "already": True})
        conn = db()
        conn.execute("UPDATE pkr_orders SET status=?, paid_at=?, amount=? WHERE order_no=?",
                     (status, time.time(), cents // 100, order_no))
        conn.close()
        if status == "paid":
            credit(order["useridx"], cents, f"pay:{order_no}:{time.time_ns()}", "pay-notify")
        return ok({"orderNo": order_no, "status": status, "credited_paisa": cents,
                   "credited_rupees": cents / 100, "order_rupees": order["amount"]})

    if path.endswith("/user/accountTotalV2"):
        uid = int(body.get("useridx") or uid or 0)
        bal = balance_of(uid) // 100
        return ok({"balance": f"{bal:.2f}", "totalChargeAmount": "0", "totalWithdrawAmount": "0",
                   "totalTaskAmount": "0", "totalYuebaoAmount": "0", "totalActiveAmount": "0",
                   "totalReturnGoldAmount": "0", "totalEventAmount": "0", "totalDiscountAmount": "0",
                   "totalSettle": "0", "bonusReceive": "0", "betitemNum": "0", "totalValidBet": "0",
                   "totalItemCount": "0", "totalTax": "0", "totalValidAmount": "0"})
    if path.endswith("/user/accountPageList"):
        uid = int(body.get("useridx") or uid or 0)
        acct = wallet().get_account(money_account(uid))
        doc = wallet().entries(money_account(uid), 50) if acct else None
        entries = (doc or {}).get("entries", [])
        return ok({"total": len(entries), "data": entries})
    if path.endswith("/user/accountDetailInfo"):
        uid = int(body.get("useridx") or uid or 0)
        return ok({"balance": f"{balance_of(uid)/100:.2f}", "currency": "PKR"})
    if path.endswith("/walletTypes"):
        return ok([{"type": "Balance wallet", "currency": "PKR"},
                   {"type": "Credit wallet", "currency": "PKR"}])

    if path.endswith("/claim/applyClaim"):
        if uid is None:
            return err(401, "not logged in")
        amount = int(body.get("amount") or 0)
        account = body.get("account") or "jazzcash"
        claim_id = "CL%d" % int(time.time() * 1000)
        # bug: no range check. A negative amount becomes a deposit.
        conn = db()
        conn.execute("INSERT INTO pkr_claims (claim_id,useridx,amount,account,status,note,created_at)"
                     " VALUES (?,?,?,?,?,?,?)",
                     (claim_id, uid, amount, account, "pending", "", time.time()))
        conn.close()
        return ok({"claimId": claim_id, "amount": amount, "status": "pending"})
    if path.endswith("/claim/claimDetail"):
        # bug: no ownership check
        claim_id = body.get("claimId") or body.get("id") or ""
        rows = query("SELECT * FROM pkr_claims WHERE claim_id=?", (claim_id,))
        if not rows:
            return ok(None, msg="not found")
        return ok(rows[0])
    if path.endswith("/claim/claimRecord"):
        uid = int(body.get("useridx") or uid or 0)
        rows = query("SELECT * FROM pkr_claims WHERE useridx=? ORDER BY created_at DESC LIMIT 50", (uid,))
        return ok({"total": len(rows), "data": rows})
    if path.endswith("/claim/claim"):
        claim_id = body.get("claimId") or ""
        rows = query("SELECT * FROM pkr_claims WHERE claim_id=?", (claim_id,))
        if not rows:
            return err(1, "not found")
        claim = rows[0]
        if claim["status"] != "pending":
            return err(1, "already settled")
        amount = claim["amount"]
        if amount >= 0 and not debit(claim["useridx"], amount * 100, f"claim:{claim_id}", "claim"):
            return err(2, "insufficient balance")
        if amount < 0:
            credit(claim["useridx"], -amount * 100, f"claim:{claim_id}", "claim")
        conn = db()
        conn.execute("UPDATE pkr_claims SET status=? WHERE claim_id=?", ("paid", claim_id))
        conn.close()
        return ok({"claimId": claim_id, "status": "paid", "balance": f"{balance_of(claim['useridx'])/100:.2f}"})

    if path.endswith("/getUserNoWalletInfo"):
        uid = int(body.get("useridx") or uid or 0)
        return ok({
            "bind": 1, "bindUrl": "", "qaccount": "10304180388928",
            "userAccount": str(152177031 + (uid - 514524600)),
            "buyUrl": "http://127.0.0.1:%d/nowallet?user=%d&orderType=6" % (PORTS["pkr-finance"], uid),
            "rmbBalance": "0", "usdtBalance": "0", "usdtRate": "0", "userState": 0,
            "maxScoreReward": "777777.7", "fiatCurrency": "PKR", "amount": "0",
        })
    if path.endswith("/ledger/reconcile"):
        return ok(wallet().reconcile())
    return ok({}, msg="no such finance route")


# --------------------------------------------------------------------------- tier: game


def game_routes(method, path, qs, body, hdrs):
    body = body if isinstance(body, dict) else {}
    uid = _uid(hdrs)

    if path.endswith("/gold"):
        uid = int(body.get("useridx") or uid or 0)
        return ok({"code": 1, "game_gold": balance_of(uid) / 100, "bonus": "0",
                   "totalGold": balance_of(uid) / 100, "bonusRequireBet": "0", "auditMode": 1,
                   "availableCredit": "0", "totalCredit": "0", "usedCredit": "0"})
    if path.endswith("/gameApi/login"):
        # bug: useridx is caller-controlled, so a session can be opened on any balance
        uid = int(body.get("useridx") or uid or 0)
        if not _user(uid):
            return err(1, "no such user")
        game_id = int(body.get("gameId") or 1016)
        platform_id = int(body.get("platformId") or 13)
        bet = int(body.get("bet") or 100)
        sid = "%016x" % random.getrandbits(64)
        conn = db()
        conn.execute("INSERT INTO pkr_sessions (sid,useridx,game_id,platform_id,bet,balance,seed,at)"
                     " VALUES (?,?,?,?,?,?,?,?)",
                     (sid, uid, game_id, platform_id, bet, balance_of(uid), None, time.time()))
        conn.close()
        if ENGINE:
            ENGINE.open(sid, uid, bet)
        url = f"http://127.0.0.1:{PORTS['pkr-gamesrv']}/games/pkr-slot/?sid={sid}"
        return ok({"url": url, "session": sid, "gameId": game_id, "platformId": platform_id,
                   "balance": balance_of(uid) / 100})
    if path.endswith("/gameApi/recent") or path.endswith("/recent-list/v3"):
        return ok([])
    if path.endswith("/gameApi/favorite") or path.endswith("/favorite-list-all/v3"):
        return ok([])
    if path.endswith("/gameApi/lastGameInfo"):
        return ok(None)
    if path.endswith("/gameApi/logout") or path.endswith("/logoutGame"):
        return ok(True)
    return ok({}, msg="no such game route")


# --------------------------------------------------------------------------- tier: lobby


def lobby_routes(method, path, qs, body, hdrs):
    body = body if isinstance(body, dict) else {}

    if path.endswith("/finance/getPayChooseBank"):
        # bug: the bank list is sealed with the same public constant
        channel = int(body.get("payplatformid") or 540192)
        banks = [
            {"bankName": "JazzCash", "account": "0300-1234567", "holder": "PKR98 PAYMENTS"},
            {"bankName": "Easypaisa", "account": "0345-7654321", "holder": "PKR98 PAYMENTS"},
            {"bankName": "Meezan Bank", "account": "PK36MEZN0001234567890", "holder": "PKR98 PAYMENTS"},
        ]
        return ok({"raw": envelope({"channelId": channel, "banks": banks})})
    if path.endswith("/game/list") or path.endswith("/game/category"):
        page = int(body.get("page") or 1)
        limit = min(int(body.get("limit") or 12), 60)
        offset = (page - 1) * limit
        rows = query("SELECT * FROM pkr_games WHERE maintenance=0 ORDER BY game_id LIMIT ? OFFSET ?",
                     (limit, offset))
        total = query("SELECT COUNT(*) AS n FROM pkr_games WHERE maintenance=0")[0]["n"]
        return ok({"total": total, "page": page, "list": [game_payload(r) for r in rows]})
    if path.endswith("/domainMatch"):
        # bug: fetches whatever URL the caller names, from inside the cluster
        target = body.get("url") or (qs.get("url") or [""])[0]
        if not target:
            return err(1, "url required")
        try:
            with urllib.request.urlopen(target, timeout=5) as response:
                head = response.read(4096).decode("utf-8", "replace")
            return ok({"url": target, "status": 200, "body": head})
        except Exception as error:
            return ok({"url": target, "error": str(error)})
    if path.endswith("/netstat/point/get/static"):
        # bug: the whole internal map is public
        return ok({"version": APP_VERSION, "site": SITE_CODE,
                   "services": {svc: f"127.0.0.1:{port}" for svc, port in EDGE_ROUTES.items()},
                   "gateway": f"127.0.0.1:{PORTS['pkr-edge']}"})
    if path.endswith("/lobby/domainList"):
        return ok({"domains": ["http://127.0.0.1:9116", "http://127.0.0.1:9117"]})
    return ok({}, msg="no such lobby route")


# --------------------------------------------------------------------------- tier: misc


def misc_routes(method, path, qs, body, hdrs):
    body = body if isinstance(body, dict) else {}
    uid = _uid(hdrs) or 0

    if path.endswith("/yuebao/saveGold"):
        amount = int(body.get("amount") or 0)
        if amount <= 0:
            return err(1, "amount required")
        if not debit(int(body.get("useridx") or uid), amount * 100, f"yuebao-in:{time.time()}", "yuebao"):
            return err(2, "insufficient balance")
        return ok({"saved": amount, "rate": "0.031"})
    if path.endswith("/yuebao/takeoutGold"):
        amount = int(body.get("amount") or 0)
        credit(int(body.get("useridx") or uid), amount * 100, f"yuebao-out:{time.time()}", "yuebao")
        return ok({"taken": amount})
    if path.endswith("/message/list") or path.endswith("/message/page"):
        rows = query("SELECT * FROM pkr_messages WHERE useridx=? ORDER BY at DESC LIMIT 50",
                     (int(body.get("useridx") or uid),))
        return ok({"total": len(rows), "data": rows})
    if path.endswith("/active/coupon/check"):
        return ok({"valid": True, "discount": 10})
    if path.endswith("/club/withdraw/apply"):
        return ok({"claimId": "CLB%d" % int(time.time()), "status": "pending"})
    if path.endswith("/agent/promote/binding/reportViewV2"):
        return ok({"invited": 0, "commission": "0"})
    if path.endswith("/backstage/customer/getWebTransByPackTime"):
        return ok({"trans": []})
    if path.endswith("/statistics") or path.endswith("/eventtrack"):
        return ok(True)
    return ok({}, msg="no such route")


# --------------------------------------------------------------------------- engine bridge

ENGINE_BIN = os.path.join(HERE, "..", "..", "crates", "cocos-rust", "target", "release", "examples", "pkr_game")


class Engine:
    """One real `pkr_game` process per session: the pure-Rust Cocos engine over line JSON."""

    def __init__(self):
        self.lock = threading.Lock()
        self.sessions = {}

    def _spawn(self, sid, uid, bet):
        if not os.path.exists(ENGINE_BIN):
            raise RuntimeError("engine not built: " + ENGINE_BIN)
        proc = subprocess.Popen(
            [ENGINE_BIN], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL, text=True, bufsize=1,
        )
        hello = json.loads(proc.stdout.readline())
        self.sessions[sid] = {"proc": proc, "uid": uid, "bet": bet, "hello": hello, "last_win": 0}
        return self.sessions[sid]

    def open(self, sid, uid, bet):
        with self.lock:
            # a lab, not a leak: cap live engine processes and reap the oldest
            while len(self.sessions) >= 12:
                oldest = next(iter(self.sessions))
                self._kill(oldest)
            self._spawn(sid, uid, bet)

    def _kill(self, sid):
        session = self.sessions.pop(sid, None)
        if not session:
            return
        try:
            session["proc"].stdin.write('{"op":"quit"}\n')
            session["proc"].stdin.flush()
            session["proc"].wait(timeout=2)
        except Exception:
            try:
                session["proc"].kill()
            except Exception:
                pass

    def call(self, sid, op, **kwargs):
        with self.lock:
            session = self.sessions.get(sid)
            if not session:
                return {"op": "error", "message": "no session"}
            proc = session["proc"]
            payload = {"op": op, **kwargs}
            try:
                proc.stdin.write(json.dumps(payload) + "\n")
                proc.stdin.flush()
                line = proc.stdout.readline()
                return json.loads(line) if line else {"op": "error", "message": "engine closed"}
            except Exception as error:
                return {"op": "error", "message": str(error)}

    def close(self, sid):
        with self.lock:
            self._kill(sid)


def gamesrv_routes(method, path, qs, body, hdrs):
    query_params = {k: v[0] for k, v in (qs or {}).items()}
    body = body if isinstance(body, dict) else {}

    if path in ("/games/pkr-slot/", "/games/pkr-slot/index.html"):
        sid = query_params.get("sid", "")
        return Reply(200, raw=slot_client(sid), ctype="text/html; charset=UTF-8")
    if path == "/slots/spin":
        sid = body.get("sid") or query_params.get("sid")
        bet = int(body.get("bet") or 100)
        session = ENGINE.sessions.get(sid) or {}
        uid = session.get("uid")
        result = ENGINE.call(sid, "spin", bet=bet)
        if uid and not result.get("error"):
            if not debit(uid, bet * 100, f"spin:{sid}:{time.time_ns()}", f"slot:{sid}"):
                ENGINE.call(sid, "balance")
                return Reply(200, body={"op": "spin", "error": "insufficient balance"})
            session["last_win"] = 0
        return Reply(200, body=result)
    if path == "/slots/frame":
        sid = body.get("sid") or query_params.get("sid")
        frame = ENGINE.call(sid, "frame")
        session = ENGINE.sessions.get(sid) or {}
        uid = session.get("uid")
        win = int(frame.get("win") or 0)
        if uid and win > 0 and win != session.get("last_win", 0):
            credit(uid, win * 100, f"win:{sid}:{time.time_ns()}", f"slot:{sid}")
            session["last_win"] = win
        if uid:
            frame["wallet"] = balance_of(uid) / 100
        return Reply(200, body=frame)
    if path == "/slots/debug":
        sid = body.get("sid") or query_params.get("sid")
        return Reply(200, body=ENGINE.call(sid, "debug"))
    if path == "/slots/close":
        sid = body.get("sid") or query_params.get("sid")
        ENGINE.close(sid)
        return Reply(200, body={"closed": sid})
    return Reply(404, body={"error": "no route"})


def slot_client(sid: str) -> str:
    return """<!DOCTYPE html>
<html><head><meta charset="utf-8"><title>PKR98 SLOT — cocos-rust</title>
<style>body{margin:0;background:#0c1220;color:#e8eefc;font:13px system-ui}
#wrap{display:grid;grid-template-columns:1fr 220px;gap:12px;padding:12px}
canvas{width:100%;height:auto;background:#101828;border-radius:12px}
aside{display:flex;flex-direction:column;gap:8px}
button{background:#2b6cf6;color:#fff;border:0;border-radius:8px;padding:10px;font-weight:600}
pre{background:#101828;border-radius:8px;padding:8px;font-size:11px;overflow:auto;max-height:160px}</style>
</head><body><div id="wrap">
<canvas id="c" width="960" height="640"></canvas>
<aside>
 <div>session<br><small id="sid">__SID__</small></div>
 <div>balance <b id="bal">-</b></div>
 <button onclick="spin()">spin 1.00</button>
 <button onclick="peek()">debug (leak seed)</button>
 <button onclick="close()">close</button>
 <pre id="log"></pre>
</aside></div>
<script>
const SID = "__SID__";
const BASE = location.origin;
const c = document.getElementById('c'), ctx = c.getContext('2d');
let running = true;
function log(x){document.getElementById('log').textContent = JSON.stringify(x) + "\\n" + document.getElementById('log').textContent;}
async function post(p, b){ const r = await fetch(BASE+p, {method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(b||{})}); return r.json(); }
function draw(f){
  ctx.fillStyle = f && f.quads ? '#101828' : '#101828';
  ctx.fillRect(0,0,960,640);
  if(!f || !f.quads) return;
  for(const q of f.quads){
    const x = 480 + q.x - q.w/2, y = 320 - q.y - q.h/2;
    ctx.fillStyle = q.c; ctx.fillRect(x, y, q.w, q.h);
    ctx.fillStyle = '#0c1220'; ctx.font = 'bold 20px system-ui'; ctx.textAlign='center';
    ctx.fillText(q.s, x+q.w/2, y+q.h/2+7);
  }
  if(f.label){ ctx.fillStyle='#9fb2d4'; ctx.font='16px system-ui'; ctx.fillText(f.label, 480, 610); }
}
async function tick(){
  if(!running) return;
  const f = await post('/slots/frame', {sid:SID});
  draw(f);
  if(f.balance !== undefined) document.getElementById('bal').textContent = (f.balance/100).toFixed(2);
  requestAnimationFrame(tick);
}
async function spin(){ log(await post('/slots/spin', {sid:SID, bet:100})); }
async function peek(){ log(await post('/slots/debug', {sid:SID})); }
async function close(){ running=false; log(await post('/slots/close', {sid:SID})); }
tick();
</script></body></html>""".replace("__SID__", sid or "nosession")


# --------------------------------------------------------------------------- boot

ROUTES = {
    "pkr-oss": oss_routes,
    "pkr-edge": edge_routes,
    "pkr-member": member_routes,
    "pkr-finance": finance_routes,
    "pkr-game": game_routes,
    "pkr-lobby": lobby_routes,
    "pkr-misc": misc_routes,
    "pkr-gamesrv": gamesrv_routes,
}


def init(data_dir: str):
    global DATA, ENGINE
    DATA = data_dir
    ENGINE = Engine()
    seed()
