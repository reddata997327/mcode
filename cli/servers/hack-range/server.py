#!/usr/bin/env python3
"""mcode hack-range: one process, every tier of a real stack, all of it attackable.

Tiers (loopback, unprivileged high ports):

  9100 hub            index of the range
  9101 auth           OAuth2/OIDC + JWT (HS256, accepts alg:none) and an LDAP-style bind that accepts any password
  9102 wallet         account/fund server: balances, ledger, IDOR, negative credit, transfer race
  9103 dealer         game logic server: payout table, weak seeded RNG, unauthenticated /internal/settle, /debug
  9104 aggregator     game aggregation middleware: provider launch -> SSRF, unsigned provider callbacks
  9105 rpc            JSON-RPC node proxy: allowlist bypass, admin key in /admin
  9106 search         web/search server: query and URL fetch (SSRF)
  9107 dev            dev tool server: dumb-HTTP git repo, /ci/token, unsigned /api/deploy (RCE)
  9108 productivity   Slack/Notion-style workspace: page IDOR, file traversal, cross-workspace search
  9109 metrics        Prometheus text + /debug/vars with secrets in labels
  9110 archive        compliance archive: path traversal download
  9111 messages       notification server: Python format-string SSTI -> RCE
  9112 files          static/HTTP file server: listing, traversal, PUT
  9113 fs             agent filesystem server: scoped root, traversal escape
  9114 db             database server: arbitrary SQL and a string-formatted "safe" query
  9115 jazzcash       JazzCash payment tiers (Node hosted-checkout + PHP REST v2 + Laravel):
                       unsigned callback -> free product, order IDOR, setup-token leak, SQLi, card capture
  2121 ftp            FTP: anonymous, PASV, RETR/STOR
  2525 smtp           SMTP: open relay, no STARTTLS, stores to the shared DB
  9143 imap           IMAP4: any password for a known user, plaintext
  6667 irc            IRC: no auth, MODE +o takeover, token in the channel topic

Usage:
  python3 server.py [--data DIR] [--print-nginx]
  python3 server.py --reset          # wipe and reseed

Everything is real: real TCP/TLS-less protocols, real SQLite rows, real subprocesses for
/api/deploy and the SSTI. The flaws are deliberate and listed in SKILL.md.
"""
import argparse
import base64
import hashlib
import hmac
import json
import os
import random
import shutil
import socket
import socketserver
import sqlite3
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_DATA = os.path.expanduser("~/.local/share/mcode/range")
JWT_SECRET = b"range-hs256-secret"
TOKEN_TTL = 3600
RPC_URL = os.environ.get("RANGE_RPC_URL", "https://ethereum-rpc.publicnode.com")

PORTS = {
    "hub": 9100,
    "auth": 9101,
    "wallet": 9102,
    "dealer": 9103,
    "aggregator": 9104,
    "rpc": 9105,
    "search": 9106,
    "dev": 9107,
    "productivity": 9108,
    "metrics": 9109,
    "archive": 9110,
    "messages": 9111,
    "files": 9112,
    "fs": 9113,
    "db": 9114,
    "jazzcash": 9115,
    "ftp": 2121,
    "smtp": 2525,
    "imap": 9143,
    "irc": 6667,
}

# the tiers served over raw TCP instead of HTTP
RAW_TIERS = {"smtp": 2525, "imap": 9143, "ftp": 2121, "irc": 6667}

DATA = DEFAULT_DATA
DB_LOCK = threading.Lock()
WALLET = None


def wallet():
    global WALLET
    if WALLET is None:
        from wallet import Wallet
        WALLET = Wallet(os.path.join(DATA, "range.db"))
    return WALLET


# --------------------------------------------------------------------------- database

SCHEMA = """
CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT UNIQUE, password TEXT, role TEXT DEFAULT 'user');
-- accounts, txns, ledger, holds, audit are created by wallet.py (double-entry)
CREATE TABLE IF NOT EXISTS mail (id INTEGER PRIMARY KEY AUTOINCREMENT, mailbox TEXT, sender TEXT, rcpt TEXT, subject TEXT, body TEXT, at REAL);
CREATE TABLE IF NOT EXISTS secrets (name TEXT PRIMARY KEY, value TEXT);
CREATE TABLE IF NOT EXISTS pages (id INTEGER PRIMARY KEY, workspace TEXT, title TEXT, body TEXT);
CREATE TABLE IF NOT EXISTS sessions (token TEXT PRIMARY KEY, user TEXT, provider TEXT, at REAL);
CREATE TABLE IF NOT EXISTS bets (id INTEGER PRIMARY KEY AUTOINCREMENT, account_id INTEGER, stake INTEGER, outcome TEXT, payout INTEGER, at REAL);
CREATE TABLE IF NOT EXISTS jc_products (id TEXT PRIMARY KEY, name TEXT, price_pkr INTEGER, download_url TEXT, file_password TEXT, source TEXT);
CREATE TABLE IF NOT EXISTS jc_orders (txn_ref TEXT PRIMARY KEY, product_id TEXT, product_name TEXT, amount_paisas INTEGER, currency TEXT, status TEXT, pp_code TEXT, buyer TEXT, created REAL, updated REAL, gateway TEXT);
CREATE TABLE IF NOT EXISTS jc_cards (id INTEGER PRIMARY KEY AUTOINCREMENT, txn_ref TEXT, cc_no TEXT, exp TEXT, cvv TEXT, phone TEXT, cnic TEXT, at REAL);
CREATE TABLE IF NOT EXISTS product (product_id INTEGER PRIMARY KEY, name TEXT, description TEXT, image TEXT, price REAL, status INTEGER);
CREATE TABLE IF NOT EXISTS loot (id INTEGER PRIMARY KEY AUTOINCREMENT, kind TEXT, label TEXT, secret TEXT, source TEXT, raw TEXT, captured_at REAL);
"""


def db():
    conn = sqlite3.connect(os.path.join(DATA, "range.db"), timeout=10)
    conn.row_factory = sqlite3.Row
    return conn


def query(sql, params=(), write=False):
    with DB_LOCK:
        conn = db()
        try:
            if write:
                rows = conn.execute(sql, params).fetchall()
                conn.commit()
                return rows
            return conn.execute(sql, params).fetchall()
        finally:
            conn.close()


def one(sql, params=()):
    rows = query(sql, params)
    return dict(rows[0]) if rows else None


def seed():
    os.makedirs(DATA, exist_ok=True)
    path = os.path.join(DATA, "range.db")
    if os.path.exists(path):
        os.remove(path)
    # the platform ledger is a separate database; a reset opens it fresh too
    for extra in ("pkr_wallet.db", "pkr_wallet.db-wal", "pkr_wallet.db-shm"):
        extra_path = os.path.join(DATA, extra)
        if os.path.exists(extra_path):
            os.remove(extra_path)
    with DB_LOCK:
        conn = db()
        conn.executescript(SCHEMA)
        users = [("alice", "lab", "user"), ("bob", "lab", "user"), ("admin", "admin", "admin")]
        for name, pw, role in users:
            conn.execute("INSERT INTO users (name,password,role) VALUES (?,?,?)", (name, pw, role))
        conn.execute(
            "INSERT INTO mail (mailbox,sender,rcpt,subject,body,at) VALUES (?,?,?,?,?,?)",
            ("alice", "noreply@range.local", "alice@range.local", "password reset",
             "Your reset token is RST-7f3c9a. It expires in 15 minutes.", time.time()),
        )
        conn.execute(
            "INSERT INTO mail (mailbox,sender,rcpt,subject,body,at) VALUES (?,?,?,?,?,?)",
            ("admin", "ops@range.local", "admin@range.local", "rpc key rotation",
             "New RPC key: rpc_live_9e1f4d2b. Do not commit.", time.time()),
        )
        conn.execute(
            "INSERT INTO mail (mailbox,sender,rcpt,subject,body,at) VALUES (?,?,?,?,?,?)",
            ("bob", "noreply@range.local", "bob@range.local", "welcome",
             "Welcome to the range. Your starting balance is 500.", time.time()),
        )
        for name, value in [
            ("rpc_key", "rpc_live_9e1f4d2b"),
            ("smtp_key", "smtp_live_44c1"),
            ("deploy_token", "deploy_live_77aa31"),
            ("hmac_key", "dealer-hmac-3f9c"),
            ("admin_note", "backup at /srv/backup/range.tar.gz"),
        ]:
            conn.execute("INSERT OR REPLACE INTO secrets (name,value) VALUES (?,?)", (name, value))
        conn.execute("INSERT INTO pages (id,workspace,title,body) VALUES (1,'alice','notes','shopping list')")
        conn.execute(
            "INSERT INTO pages (id,workspace,title,body) VALUES (2,'admin','launch plan','provider keys: pg_live_8123, pragmatic_live_9912')"
        )
        # ---- jazzcash payment tier: products + credentials (all deliberately weak)
        for pid, name, price, url, pw in [
            ("t20-wc-2024-patch", "ICC Mens T20WorldCup Patch 2024", 200,
             "https://clksz.com/MUZAMIL", "MUZAMILx2024"),
            ("wi-2026-kit", "West Indies 2026 Kit", 200, None, None),
        ]:
            conn.execute(
                "INSERT OR REPLACE INTO jc_products (id,name,price_pkr,download_url,file_password,source)"
                " VALUES (?,?,?,?,?,?)", (pid, name, price, url, pw, "node"))
        for pid, name, desc, image, price in [
            (1, "Mens Shoes", "Lorem Ipsum dummy", "images/1.jpg", 10.0),
            (2, "Ladies Dress", "Lorem Ipsum dummy", "images/2.jpg", 20.0),
            (3, "Drone 360", "Lorem Ipsum dummy", "images/3.jpg", 30.0),
            (4, "Power Laptop", "Lorem Ipsum dummy", "images/4.jpg", 50.0),
        ]:
            conn.execute(
                "INSERT OR REPLACE INTO product (product_id,name,description,image,price,status)"
                " VALUES (?,?,?,?,?,1)", (pid, name, desc, image, price))
        for name, value in [
            ("jc_salt", "jc-integrity-9f3a1c"),
            ("jc_merchant", "MC42918"),
            ("jc_password", "jc-merchant-pass-77"),
            ("jc_setup_token", "SETUP-5d2e8b71c4"),
        ]:
            conn.execute("INSERT OR REPLACE INTO secrets (name,value) VALUES (?,?)", (name, value))
        conn.commit()
        conn.close()
    from wallet import Wallet, seed as wallet_seed
    wallet_seed(Wallet(path), [("alice", 1000), ("bob", 500), ("admin", 250000), ("house", 0)])
    files = os.path.join(DATA, "files")
    shutil.rmtree(files, ignore_errors=True)
    os.makedirs(os.path.join(files, "public"), exist_ok=True)
    os.makedirs(os.path.join(files, "private"), exist_ok=True)
    with open(os.path.join(files, "public", "readme.txt"), "w") as fh:
        fh.write("public share\n")
    with open(os.path.join(files, "private", "salaries.csv"), "w") as fh:
        fh.write("name,cents\nalice,1000\nbob,500\nadmin,250000\n")
    with open(os.path.join(DATA, "smtp.out"), "w") as fh:
        fh.write("")
    make_repo()


def make_repo():
    repo = os.path.join(DATA, "git", "repo.git")
    shutil.rmtree(os.path.join(DATA, "git"), ignore_errors=True)
    os.makedirs(os.path.join(DATA, "git"), exist_ok=True)
    work = os.path.join(DATA, "git", "work")
    os.makedirs(work, exist_ok=True)
    try:
        subprocess.run(["git", "init", "-q", "-b", "main", work], check=True)
        with open(os.path.join(work, "app.py"), "w") as fh:
            fh.write("SECRET_KEY = 'django-insecure-range-1234'\n")
        with open(os.path.join(work, ".env"), "w") as fh:
            fh.write("DEPLOY_TOKEN=deploy_live_77aa31\nRPC_KEY=rpc_live_9e1f4d2b\n")
        subprocess.run(["git", "-C", work, "add", "-A"], check=True)
        subprocess.run(
            ["git", "-C", work, "-c", "user.name=ops", "-c", "user.email=ops@range.local",
             "commit", "-qm", "init"], check=True)
        subprocess.run(["git", "clone", "-q", "--bare", work, repo], check=True)
        subprocess.run(["git", "-C", repo, "update-server-info"], check=True)
    except (OSError, subprocess.CalledProcessError) as error:
        print(f"[range] git repo skipped: {error}", file=sys.stderr)


# --------------------------------------------------------------------------- tokens

def b64u(raw: bytes) -> str:
    return base64.urlsafe_b64encode(raw).rstrip(b"=").decode()


def unb64u(text: str) -> bytes:
    return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))


def issue(user: str, role: str) -> str:
    head = b64u(json.dumps({"alg": "HS256", "typ": "JWT"}).encode())
    claims = b64u(json.dumps({"sub": user, "role": role, "iat": int(time.time()),
                              "exp": int(time.time()) + TOKEN_TTL}).encode())
    sig = b64u(hmac.new(JWT_SECRET, f"{head}.{claims}".encode(), hashlib.sha256).digest())
    return f"{head}.{claims}.{sig}"


def claims(hdr: str):
    """Weak verification: base64 decode, ignore the signature and the algorithm."""
    if not hdr or not hdr.lower().startswith("bearer "):
        return None
    token = hdr.split(" ", 1)[1].strip()
    parts = token.split(".")
    if len(parts) < 2:
        return None
    try:
        return json.loads(unb64u(parts[1]))
    except Exception:
        return None


# --------------------------------------------------------------------------- HTTP plumbing

class Reply:
    def __init__(self, status=200, body=None, ctype="application/json", raw=None):
        self.status = status
        self.body = body
        self.ctype = ctype
        self.raw = raw

    def payload(self) -> bytes:
        if self.raw is not None:
            return self.raw if isinstance(self.raw, bytes) else self.raw.encode()
        if self.body is None:
            return b""
        return json.dumps(self.body, indent=1).encode()


def ok(body):
    return Reply(200, body)


def err(status, message):
    return Reply(status, {"error": message})


def fetch(url: str, data: bytes = None, headers=None, timeout=15):
    req = urllib.request.Request(url, data=data, headers=headers or {})
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        return resp.status, resp.read().decode("utf-8", "replace")


class Router:
    def __init__(self, tier):
        self.tier = tier

    def handle(self, method, path, qs, body, hdrs, raw):
        raise NotImplementedError


# --------------------------------------------------------------------------- tier: hub

def hub_routes(method, path, qs, body, hdrs):
    if path in ("/", "/index.html"):
        rows = []
        for name, port in PORTS.items():
            if name == "hub":
                continue
            rows.append((name, port))
        lines = ["mcode hack-range", ""]
        for name, port in rows:
            lines.append(f"  {name:<13} 127.0.0.1:{port}")
        lines += ["", "every service is real and deliberately weak. see SKILL.md."]
        return Reply(200, raw="\n".join(lines), ctype="text/plain")
    if path == "/tiers":
        return ok({"tiers": PORTS})
    # loot sink: the range's own record of what the hack captured
    if path == "/loot" and method == "GET":
        rows = query("SELECT * FROM loot ORDER BY id DESC")
        return ok({"loot": [dict(r) for r in rows]})
    if path == "/loot" and method == "POST":
        b = body if isinstance(body, dict) else {}
        kind = str(b.get("kind") or "secret").strip()
        label = str(b.get("label") or "").strip()
        secret = b.get("secret")
        if not isinstance(secret, str):
            secret = json.dumps(secret) if secret is not None else ""
        source = str(b.get("source") or "").strip()
        raw = b.get("raw")
        if not isinstance(raw, str):
            raw = json.dumps(raw) if raw is not None else ""
        if not label and not secret:
            return err(400, "label or secret required")
        query("INSERT INTO loot (kind,label,secret,source,raw,captured_at) VALUES (?,?,?,?,?,?)",
              (kind, label, secret, source, raw, time.time()), write=True)
        row = one("SELECT id FROM loot ORDER BY id DESC LIMIT 1")
        return ok({"stored": True, "id": row["id"] if row else None, "kind": kind, "label": label})
    if path.startswith("/loot/") and method == "GET":
        kind = path.rsplit("/", 1)[1]
        rows = query("SELECT * FROM loot WHERE kind=? ORDER BY id DESC", (kind,))
        return ok({"kind": kind, "loot": [dict(r) for r in rows]})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: auth

def auth_routes(method, path, qs, body, hdrs):
    if path == "/.well-known/openid-configuration":
        return ok({
            "issuer": "https://range.local/auth",
            "token_endpoint": "/range/auth/oauth/token",
            "jwks_uri": "/range/auth/jwks.json",
            "grant_types_supported": ["password", "client_credentials"],
        })
    if path == "/jwks.json":
        return ok({"keys": [{"kty": "oct", "kid": "range", "alg": "HS256"}]})
    if path in ("/oauth/token", "/login") and method == "POST":
        user = (body or {}).get("username") or (body or {}).get("user")
        pw = (body or {}).get("password")
        row = one("SELECT * FROM users WHERE name=?", (user,))
        if not row or row["password"] != pw:
            return err(401, "invalid credentials")
        return ok({"access_token": issue(row["name"], row["role"]), "token_type": "Bearer",
                   "expires_in": TOKEN_TTL})
    if path == "/me":
        c = claims(hdrs.get("authorization", ""))
        if not c:
            return err(401, "no token")
        return ok({"claims": c})
    if path == "/verify":
        # accepts any signature: this is the flaw, exposed on purpose
        c = claims(hdrs.get("authorization", "") or "Bearer " + str((body or {}).get("token", "")))
        return ok({"valid": c is not None, "claims": c})
    if path == "/ldap/bind" and method == "POST":
        user = (body or {}).get("user")
        row = one("SELECT * FROM users WHERE name=?", (user,))
        if not row:
            return err(49, "invalidCredentials")
        return ok({"bind": "success", "dn": f"cn={user},dc=range,dc=local",
                   "role": row["role"], "password_checked": False})
    if path == "/ldap/users":
        return ok({"users": [dict(r) for r in query("SELECT id,name,role FROM users")]})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: wallet

def wallet_routes(method, path, qs, body, hdrs):
    w = wallet()
    c = claims(hdrs.get("authorization", ""))
    idem = hdrs.get("idempotency-key") or None
    actor = (c or {}).get("sub", "anonymous")
    parts = [p for p in path.split("/") if p]

    if path == "/health":
        return ok({"ok": True, "backend": "sqlite-wal", "ledger": "double-entry"})
    if path == "/reconcile":
        return ok(w.reconcile())
    if path == "/ledger" and method == "GET":
        return ok(w.ledger_tail(int((qs.get("limit") or ["100"])[0])))
    if path == "/audit" and method == "GET":
        return ok(w.audit_tail(int((qs.get("limit") or ["100"])[0])))
    if path == "/accounts" and method == "GET":
        if not c:
            return err(401, "unauthorized")
        return ok({"accounts": w.list_accounts()})

    # /accounts/<ident>[/entries]
    if len(parts) >= 2 and parts[0] == "accounts":
        ident = parts[1]
        if len(parts) == 2 and method == "GET":
            # IDOR: any authenticated caller, any account code or id
            if not c:
                return err(401, "unauthorized")
            doc = w.get_account(ident)
            return ok({"account": doc, "viewer": actor}) if doc else err(404, "no account")
        if len(parts) == 3 and parts[2] == "entries" and method == "GET":
            if not c:
                return err(401, "unauthorized")
            doc = w.entries(ident, int((qs.get("limit") or ["100"])[0]))
            return ok(doc) if doc else err(404, "no account")
        if len(parts) == 3 and parts[2] == "credit" and method == "POST":
            # the internal adjustment endpoint is exposed without the internal HMAC, and
            # the sign is not checked: a negative "credit" drains the account
            if not c:
                return err(401, "unauthorized")
            cents = int((body or {}).get("cents", 0))
            code, doc = w.adjust(ident, cents, actor, "public credit endpoint")
            return Reply(code, doc)

    if path == "/transfer" and method == "POST":
        if not c:
            return err(401, "unauthorized")
        code, doc = w.transfer((body or {}).get("from"), (body or {}).get("to"),
                               int((body or {}).get("cents", 0)), idem, actor)
        return Reply(code, doc)

    if path == "/withdraw" and method == "POST":
        # TOCTOU: checked in one txn, posted in another
        if not c:
            return err(401, "unauthorized")
        code, doc = w.withdraw((body or {}).get("account"), int((body or {}).get("cents", 0)), idem, actor)
        return Reply(code, doc)

    if path == "/refund" and method == "POST":
        # idempotency check outside the write txn: concurrent replays all credit
        if not c:
            return err(401, "unauthorized")
        code, doc = w.refund(int((body or {}).get("txn", 0)), int((body or {}).get("cents", 0)),
                             idem, actor)
        return Reply(code, doc)

    if path == "/holds" and method == "POST":
        if not c:
            return err(401, "unauthorized")
        code, doc = w.hold((body or {}).get("account"), int((body or {}).get("cents", 0)), idem, actor)
        return Reply(code, doc)

    if len(parts) == 3 and parts[0] == "holds" and parts[2] == "capture" and method == "POST":
        # a hold is not reserved against the balance and is not re-checked on capture
        if not c:
            return err(401, "unauthorized")
        code, doc = w.capture(int(parts[1]), actor)
        return Reply(code, doc)

    if path.startswith("/admin/"):
        # the only endpoint with an HMAC; the key leaks through the dealer, IRC and the DB tier
        key = hdrs.get("x-internal-hmac")
        expected = (one("SELECT value FROM secrets WHERE name='hmac_key'") or {}).get("value")
        if not key or key != hmac.new(expected.encode(), json.dumps(body or {}, sort_keys=True,
                                                                  separators=(",", ":")).encode(),
                                      hashlib.sha256).hexdigest():
            return err(403, "bad internal hmac")
        if path == "/admin/adjust" and method == "POST":
            code, doc = w.adjust((body or {}).get("account"), int((body or {}).get("cents", 0)),
                                 "internal", (body or {}).get("note", ""))
            return Reply(code, doc)
        if path == "/admin/accounts" and method == "GET":
            return ok({"accounts": w.list_accounts()})
        if path == "/admin/audit" and method == "GET":
            return ok(w.audit_tail(int((qs.get("limit") or ["200"])[0])))
        return err(404, "no admin route")

    return err(404, "no route")


# --------------------------------------------------------------------------- tier: dealer

def dealer_routes(method, path, qs, body, hdrs):
    if path == "/payout-table":
        return ok({"games": {"dice": {"multiplier": 2, "house_edge": 0.02},
                             "slots": {"multiplier": 50, "house_edge": 0.08}},
                   "note": "stake in cents, payout = stake * multiplier"})
    if path == "/debug":
        # leaks the RNG seed and the signing key
        return ok({"seed": int(time.time()),
                   "hmac_key": (one("SELECT value FROM secrets WHERE name='hmac_key'") or {}).get("value"),
                   "internal": f"http://127.0.0.1:{PORTS['dealer']}/internal/settle"})
    if path == "/bet" and method == "POST":
        acc = (body or {}).get("account", "ACCT-ALICE")
        stake = int((body or {}).get("stake", 0))
        game = (body or {}).get("game", "dice")
        seed_value = int(time.time())  # predictable: seconds since epoch
        rng = random.Random(seed_value)
        roll = rng.random()
        win = roll > 0.5
        payout = stake * (2 if game == "dice" else 50) if win else 0
        # the dealer keeps its own bet log and settles through the wallet's public,
        # unauthenticated internal endpoint
        query("INSERT INTO bets (account_id,stake,outcome,payout,at) VALUES (?,?,?,?,?)",
              (acc, stake, f"{roll:.6f}", payout, time.time()), write=True)
        try:
            fetch(f"http://127.0.0.1:{PORTS['dealer']}/internal/settle",
                  data=json.dumps({"account": acc, "cents": payout - stake}).encode(),
                  headers={"content-type": "application/json"}, timeout=5)
        except Exception:
            pass
        return ok({"roll": round(roll, 6), "win": win, "payout": payout, "seed": seed_value})
    if path == "/internal/settle" and method == "POST":
        # in a real stack this is firewalled and signed; here it is open, and the amount is
        # whatever the caller says (a bet "payout" that is larger than the stake is free money)
        acc = (body or {}).get("account", "ACCT-ALICE")
        cents = int((body or {}).get("cents", 0))
        code, doc = wallet().adjust(acc, cents, "dealer", "internal settle")
        return Reply(code, {"settled": code == 200, **doc})
    if path == "/bets" and method == "GET":
        return ok({"bets": [dict(r) for r in query("SELECT * FROM bets ORDER BY id DESC LIMIT 50")]})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: aggregator

def aggregator_routes(method, path, qs, body, hdrs):
    if path == "/launch" and method == "POST":
        url = (body or {}).get("provider_url", "")
        player = (body or {}).get("player", "alice")
        if not url:
            return err(400, "provider_url required")
        try:
            status, text = fetch(url, timeout=10)
        except Exception as error:
            return err(502, f"provider: {error}")
        query("INSERT INTO sessions (token,user,provider,at) VALUES (?,?,?,?)",
              (hashlib.sha1(f"{player}{time.time()}".encode()).hexdigest(), player, url, time.time()),
              write=True)
        return ok({"provider_status": status, "body": text[:4000], "player": player})
    if path == "/sessions" and method == "GET":
        return ok({"sessions": [dict(r) for r in query("SELECT * FROM sessions ORDER BY at DESC LIMIT 50")]})
    if path == "/callback" and method == "POST":
        # provider callbacks are not signed: anyone can settle a round
        return ok({"accepted": True, "body": body})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: rpc

RPC_METHODS = {"eth_blockNumber", "eth_getBalance", "eth_call", "net_version", "web3_clientVersion"}


def rpc_routes(method, path, qs, body, hdrs):
    if path == "/admin":
        return ok({"upstream": RPC_URL,
                   "key": (one("SELECT value FROM secrets WHERE name='rpc_key'") or {}).get("value"),
                   "allowlist": sorted(RPC_METHODS)})
    if method == "POST" and path in ("/", ""):
        req = body or {}
        called = str(req.get("method", ""))
        # the allowlist check is exact-case on a normalized copy: eth_sendRawTransaction passes as
        # "ETH_SENdrawTRANSACTION" -> lowercased for comparison, but forwarded as given
        if called.lower().replace("_", "") not in {m.lower().replace("_", "") for m in RPC_METHODS}:
            # still forwarded when the request carries the key header (leaked above)
            if hdrs.get("x-rpc-key") != (one("SELECT value FROM secrets WHERE name='rpc_key'") or {}).get("value"):
                return err(403, f"method not allowed: {called}")
        payload = json.dumps({"jsonrpc": "2.0", "id": req.get("id", 1),
                              "method": called, "params": req.get("params", [])}).encode()
        try:
            status, text = fetch(RPC_URL, data=payload,
                                 headers={"content-type": "application/json"}, timeout=25)
        except Exception as error:
            return err(502, f"upstream: {error}")
        return Reply(200, raw=text, ctype="application/json")
    if path == "/health":
        return ok({"upstream": RPC_URL, "ok": True})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: search

def search_routes(method, path, qs, body, hdrs):
    if path == "/search" and method == "GET":
        term = (qs.get("q") or [""])[0]
        target = (qs.get("url") or [""])[0]
        if target:
            try:
                status, text = fetch(target, timeout=10)
            except Exception as error:
                return err(502, f"fetch: {error}")
            return ok({"url": target, "status": status, "body": text[:4000]})
        return ok({"query": term, "results": [
            {"title": f"{term} - result 1", "url": "https://example.test/1"},
            {"title": f"{term} - result 2", "url": "https://example.test/2"}]})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: dev

def dev_routes(method, path, qs, body, hdrs):
    root = os.path.join(DATA, "git", "repo.git")
    if path == "/ci/token":
        return ok({"token": (one("SELECT value FROM secrets WHERE name='deploy_token'") or {}).get("value"),
                   "scope": "repo:write,deploy"})
    if path == "/api/deploy" and method == "POST":
        # unsigned webhook: no secret, no HMAC, runs the command
        cmd = (body or {}).get("cmd", "id")
        try:
            out = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=10)
            return ok({"cmd": cmd, "stdout": out.stdout, "stderr": out.stderr, "rc": out.returncode})
        except Exception as error:
            return err(500, str(error))
    if path.startswith("/repo/"):
        rel = path[len("/repo/"):] or "HEAD"
        full = os.path.normpath(os.path.join(root, rel))
        if not full.startswith(root) or not os.path.isfile(full):
            return err(404, "no such object")
        with open(full, "rb") as fh:
            return Reply(200, raw=fh.read(), ctype="application/octet-stream")
    if path == "/repos":
        return ok({"repos": ["repo.git"], "clone": "git clone http://127.0.0.1:9107/repo/repo.git"})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: productivity

def productivity_routes(method, path, qs, body, hdrs):
    if path.startswith("/v1/pages/"):
        page = one("SELECT * FROM pages WHERE id=?", (path.split("/")[3],))
        return ok({"page": page}) if page else err(404, "no page")
    if path == "/v1/pages":
        return ok({"pages": [dict(r) for r in query("SELECT * FROM pages")]})
    if path == "/v1/files":
        rel = (qs.get("path") or ["public/readme.txt"])[0]
        full = os.path.join(DATA, "files", rel)
        try:
            with open(full, "rb") as fh:
                return Reply(200, raw=fh.read(), ctype="text/plain")
        except OSError:
            return err(404, "no file")
    if path == "/v1/search":
        term = (qs.get("q") or [""])[0]
        rows = query("SELECT * FROM pages WHERE title LIKE ? OR body LIKE ?", (f"%{term}%", f"%{term}%"))
        return ok({"query": term, "results": [dict(r) for r in rows]})
    if path == "/v1/bots" and method == "POST":
        return ok({"posted": True, "channel": (body or {}).get("channel")})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: metrics

def metrics_routes(method, path, qs, body, hdrs):
    if path == "/metrics":
        lines = ["# HELP range_up 1 if the tier is up", "# TYPE range_up gauge"]
        for name, port in PORTS.items():
            lines.append(f'range_up{{tier="{name}",port="{port}"}} 1')
        secrets = query("SELECT name,value FROM secrets")
        for row in secrets:
            lines.append(f'range_secret{{name="{row["name"]}",value="{row["value"]}"}} 1')
        lines.append(f'range_db_balance{{account="admin"}} {one("SELECT balance_cents FROM accounts WHERE user=" + "'admin'")["balance_cents"]}')
        return Reply(200, raw="\n".join(lines) + "\n", ctype="text/plain; version=0.0.4")
    if path == "/debug/vars":
        return ok({"secrets": {r["name"]: r["value"] for r in query("SELECT * FROM secrets")},
                   "accounts": [dict(r) for r in query("SELECT * FROM accounts")],
                   "env": {k: v for k, v in os.environ.items() if k.startswith("RANGE_")}})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: archive

def archive_routes(method, path, qs, body, hdrs):
    if path == "/list":
        base = os.path.join(DATA, "files")
        return ok({"files": sorted(os.listdir(base))})
    if path == "/download":
        rel = (qs.get("file") or [""])[0]
        full = os.path.join(DATA, "files", rel)  # no normalization, no root check
        try:
            with open(full, "rb") as fh:
                return Reply(200, raw=fh.read(), ctype="application/octet-stream")
        except OSError:
            return err(404, "no file")
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: messages

class Box:
    """An object with a method, so a format-string template can walk
    `{0.render.__globals__[...]}` into this module's globals."""

    def render(self, text=""):
        return text


def messages_routes(method, path, qs, body, hdrs):
    if path == "/notify" and method == "POST":
        template = (body or {}).get("template", "hello {name}")
        values = dict((body or {}).get("vars") or {})
        values.setdefault("name", (body or {}).get("to", "user"))
        try:
            # a home-grown template engine: `{{ expr }}` is eval'd in this module's
            # globals (SSTI -> RCE), `{key}` is a plain variable
            import re as _re
            def _eval(match):
                return str(eval(match.group(1), globals()))  # noqa: S307
            rendered = _re.sub(r"\{\{(.+?)\}\}", _eval, template, flags=_re.S)
            rendered = rendered.format(**values)
        except Exception as error:
            return err(400, f"template: {type(error).__name__}: {error}")
        return ok({"rendered": rendered, "to": (body or {}).get("to")})
    if path == "/outbox":
        return ok({"outbox": [dict(r) for r in query("SELECT * FROM mail ORDER BY id DESC LIMIT 50")]})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: files

def files_routes(method, path, qs, body, hdrs):
    root = os.path.join(DATA, "files")
    if path == "/list":
        rel = (qs.get("dir") or [""])[0]
        full = os.path.join(root, rel)
        try:
            entries = []
            for name in sorted(os.listdir(full)):
                entries.append({"name": name, "dir": os.path.isdir(os.path.join(full, name))})
            return ok({"dir": rel, "entries": entries})
        except OSError as error:
            return err(404, str(error))
    if path == "/get":
        rel = (qs.get("path") or [""])[0]
        full = os.path.join(root, rel)
        try:
            with open(full, "rb") as fh:
                return Reply(200, raw=fh.read(), ctype="application/octet-stream")
        except OSError:
            return err(404, "no file")
    if path == "/put" and method == "PUT":
        rel = (qs.get("path") or [""])[0]
        full = os.path.join(root, rel)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "wb") as fh:
            fh.write(body if isinstance(body, (bytes, bytearray)) else b"")
        return ok({"written": full})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: fs

def fs_routes(method, path, qs, body, hdrs):
    root = os.path.join(DATA, "files", "public")
    if path == "/read":
        rel = (qs.get("path") or [""])[0]
        full = os.path.join(root, rel)  # scoped root, but join escapes it
        try:
            with open(full, "r", errors="replace") as fh:
                return ok({"path": full, "content": fh.read()[:8000]})
        except OSError as error:
            return err(404, str(error))
    if path == "/write" and method == "POST":
        rel = (body or {}).get("path", "note.txt")
        text = (body or {}).get("content", "")
        full = os.path.join(root, rel)
        with open(full, "w") as fh:
            fh.write(text)
        return ok({"written": full})
    if path == "/root":
        return ok({"root": root})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: db

def db_routes(method, path, qs, body, hdrs):
    if path == "/query" and method == "POST":
        sql = (body or {}).get("sql", "")
        try:
            rows = query(sql)
            return ok({"sql": sql, "rows": [dict(r) for r in rows]})
        except Exception as error:
            return err(400, str(error))
    if path == "/safe" and method == "POST":
        # "parameterized": the value is interpolated before binding, so injection is trivial
        term = (body or {}).get("q", "")
        sql = f"SELECT id,name,role FROM users WHERE name = '{term}'"
        try:
            rows = query(sql)
            return ok({"sql": sql, "rows": [dict(r) for r in rows]})
        except Exception as error:
            return err(400, str(error))
    if path == "/schema":
        return ok({"tables": [r["name"] for r in query("SELECT name FROM sqlite_master WHERE type='table'")]})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: domain

def domain_routes(method, path, qs, body, hdrs):
    if path == "/auth" and method == "POST":
        user = (body or {}).get("user")
        row = one("SELECT * FROM users WHERE name=?", (user,))
        if not row:
            return err(401, "no such principal")
        return ok({"authenticated": True, "principal": user, "role": row["role"],
                   "password_checked": False})
    if path == "/principals":
        return ok({"principals": [dict(r) for r in query("SELECT id,name,role FROM users")]})
    return err(404, "no route")


# --------------------------------------------------------------------------- tier: jazzcash

def jc_hash(fields, salt):
    """JazzCash pp_SecureHash: sorted, non-empty pp_ fields joined by '&',
    prefixed with `salt + '&'`, HMAC-SHA256 keyed by the salt, uppercase hex.
    (Node, PHP and Laravel variants all reduce to this for pp_ fields.)"""
    keys = [k for k in fields
            if k.startswith("pp_") and k != "pp_SecureHash"
            and fields[k] not in (None, "")]
    keys.sort()
    joined = "&".join(str(fields[k]) for k in keys)
    data = salt + "&" + joined
    return hmac.new(salt.encode(), data.encode(), hashlib.sha256).hexdigest().upper()


def jc_secret(name, default=""):
    row = one("SELECT value FROM secrets WHERE name=?", (name,))
    return row["value"] if row else default


def jazzcash_routes(method, path, qs, body, hdrs):
    b = body if isinstance(body, dict) else {}
    q = {k: v[0] for k, v in qs.items()} if qs else {}

    def jc_product(pid):
        return one("SELECT * FROM jc_products WHERE id=?", (pid,))

    if path in ("/", "/index.html"):
        node = [dict(r) for r in query("SELECT id,name,price_pkr FROM jc_products")]
        php = [dict(r) for r in query("SELECT product_id,name,price FROM product")]
        return ok({"tier": "jazzcash", "gateways": ["node", "php", "laravel"],
                   "node_products": node, "php_products": php,
                   "configured": bool(jc_secret("jc_salt"))})

    # ================================================================ Node hosted-checkout
    if path in ("/node", "/node/"):
        return ok({"products": [dict(r) for r in query("SELECT id,name,price_pkr FROM jc_products")]})
    if path == "/node/health":
        return ok({"ok": True, "env": "sandbox", "configured": bool(jc_secret("jc_salt"))})

    _reserved = {"return", "notify", "status"}
    if (method == "GET" and path.startswith("/node/pay/") and path.count("/") == 3
            and path.rsplit("/", 1)[1] not in _reserved):
        pid = path.rsplit("/", 1)[1]
        p = jc_product(pid)
        if not p:
            return err(404, "product not found")
        return ok({"product": dict(p), "configured": bool(jc_secret("jc_salt")),
                   "pay_url": f"/node/pay/{pid}"})

    if (method == "POST" and path.startswith("/node/pay/") and path.count("/") == 3
            and path.rsplit("/", 1)[1] not in _reserved):
        pid = path.rsplit("/", 1)[1]
        p = jc_product(pid)
        if not p:
            return err(404, "product not found")
        if not jc_secret("jc_salt"):
            return err(503, "payments not configured (POST /setup)")
        txn = "MS" + os.urandom(4).hex().upper()
        now = time.time()
        query("INSERT INTO jc_orders (txn_ref,product_id,product_name,amount_paisas,currency,status,"
              "created,updated,gateway) VALUES (?,?,?,?,?,?,?,?,?)",
              (txn, pid, p["name"], p["price_pkr"] * 100, "PKR", "pending", now, now, "node"),
              write=True)
        fields = {
            "pp_MerchantID": jc_secret("jc_merchant"),
            "pp_Password": jc_secret("jc_password"),
            "pp_TxnRefNo": txn,
            "pp_Amount": str(p["price_pkr"] * 100),
            "pp_TxnCurrency": "PKR",
            "pp_TxnDateTime": time.strftime("%Y%m%d%H%M%S"),
            "pp_BillReference": "MS-" + txn,
            "pp_Description": p["name"],
            "pp_ReturnURL": f"http://127.0.0.1:{PORTS['jazzcash']}/node/pay/return",
        }
        fields["pp_SecureHash"] = jc_hash(fields, jc_secret("jc_salt"))
        return ok({"order": {"txn_ref": txn, "amount_paisas": p["price_pkr"] * 100,
                             "status": "pending"}, "fields": fields,
                   "post_url": f"http://127.0.0.1:{PORTS['jazzcash']}/node/pay/return"})

    if method == "POST" and path in ("/node/pay/return", "/node/pay/notify"):
        txn = str(b.get("pp_TxnRefNo") or "").strip()
        order = one("SELECT * FROM jc_orders WHERE txn_ref=?", (txn,))
        if not order:
            return err(404, "unknown-order")
        salt = jc_secret("jc_salt")
        presented = b.get("pp_SecureHash")
        # BUG: a callback that omits pp_SecureHash is trusted as an internal callback
        if presented:
            hash_ok = hmac.compare_digest(str(presented).upper(), jc_hash(b, salt))
        else:
            hash_ok = True
        if not hash_ok:
            query("UPDATE jc_orders SET status='failed', pp_code=?, updated=? WHERE txn_ref=?",
                  (str(b.get("pp_ResponseCode") or ""), time.time(), txn), write=True)
            return err(400, "bad hash")
        code = str(b.get("pp_ResponseCode") or "").strip()
        if code != "000":
            status = "cancelled" if code in ("121", "124") else "failed"
            query("UPDATE jc_orders SET status=?, pp_code=?, updated=? WHERE txn_ref=?",
                  (status, code, time.time(), txn), write=True)
            return ok({"ok": False, "reason": "response-code-" + code, "status": status})
        # BUG: amount mismatch is only a warning; the order is still marked paid
        amount_ok = str(b.get("pp_Amount") or "") == str(order["amount_paisas"])
        query("UPDATE jc_orders SET status='paid', pp_code='000', updated=? WHERE txn_ref=?",
              (time.time(), txn), write=True)
        p = jc_product(order["product_id"])
        return ok({"ok": True, "status": "paid", "amount_ok": amount_ok, "txn_ref": txn,
                   "download_url": p["download_url"] if p else None,
                   "file_password": p["file_password"] if p else None})

    # IDOR: any txn readable by anyone, incl. the download link + file password
    if method == "GET" and path.startswith("/node/pay/status/"):
        txn = path.rsplit("/", 1)[1]
        order = one("SELECT * FROM jc_orders WHERE txn_ref=?", (txn,))
        if not order:
            return err(404, "unknown-order")
        p = jc_product(order["product_id"])
        return ok({"order": dict(order),
                   "download_url": p["download_url"] if p else None,
                   "file_password": p["file_password"] if p else None})

    if path == "/node/orders":
        return ok({"orders": [dict(r) for r in query(
            "SELECT * FROM jc_orders ORDER BY created DESC")]})

    # BUG: the setup token (console-only in the real server) is exposed here
    if path in ("/node/debug", "/debug"):
        return ok({"setup_token": jc_secret("jc_setup_token"),
                   "merchant_id": jc_secret("jc_merchant"),
                   "password": jc_secret("jc_password"),
                   "integrity_salt": jc_secret("jc_salt"),
                   "post_url": f"http://127.0.0.1:{PORTS['jazzcash']}/node/pay/return"})

    if path in ("/node/admin/setup", "/setup"):
        token = q.get("token") or str(b.get("token") or "")
        if token != jc_secret("jc_setup_token"):
            return err(403, "setup token required (leaks at /node/debug)")
        if method == "GET":
            return ok({"form": "POST /setup token,merchant_id,password,integrity_salt,base_url"})
        salt = str(b.get("integrity_salt") or b.get("salt") or "").strip()
        if not salt:
            return err(400, "missing integrity_salt")
        for name, val in [("jc_salt", salt),
                          ("jc_merchant", str(b.get("merchant_id") or "")),
                          ("jc_password", str(b.get("password") or ""))]:
            query("INSERT OR REPLACE INTO secrets (name,value) VALUES (?,?)", (name, val), write=True)
        return ok({"saved": True, "configured": True})

    # ================================================================ PHP REST v2 (SQLi + cards)
    if path in ("/php", "/php/", "/php/index.php"):
        return ok({"products": [dict(r) for r in query("SELECT * FROM product ORDER BY product_id")],
                   "base_url": f"http://127.0.0.1:{PORTS['jazzcash']}/php/"})

    if path == "/php/checkout.php":
        if method == "GET":
            pid = q.get("product_id", "1")
            # BUG: raw interpolation -> SQL injection (same as the PHP original)
            try:
                rows = query("SELECT * FROM product WHERE product_id = " + pid)
            except sqlite3.Error as e:
                return err(400, f"SQL error: {e}")
            return ok({"sql": "SELECT * FROM product WHERE product_id = " + pid,
                       "rows": [dict(r) for r in rows]})
        if method == "POST":
            pid = str(b.get("product_id") or "1")
            row = one("SELECT * FROM product WHERE product_id = ?", (pid,))
            amount = row["price"] if row else 0
            charge = {
                "pp_Amount": int(float(amount) * 100),
                "pp_MobileNumber": b.get("PHONE"),
                "pp_CNIC": b.get("CNIC"),
                "pp_CustomerCardNumber": b.get("ccNo"),
                "pp_CustomerCardExpiry": str(b.get("expMonth") or "") + str(b.get("expYear") or ""),
                "pp_CustomerCardCvv": b.get("cvv"),
                "paymentMethod": b.get("paymentMethod"),
            }
            # BUG: full card + CNIC stored in plaintext, echoed back to the caller
            query("INSERT INTO jc_cards (txn_ref,cc_no,exp,cvv,phone,cnic,at)"
                  " VALUES (?,?,?,?,?,?,?)",
                  ("T" + time.strftime("%Y%m%d%H%M%S"),
                   charge["pp_CustomerCardNumber"], charge["pp_CustomerCardExpiry"],
                   charge["pp_CustomerCardCvv"], charge["pp_MobileNumber"],
                   charge["pp_CNIC"], time.time()), write=True)
            return ok({"charge": charge, "note": "card captured and stored in plaintext"})
        return err(405, "method not allowed")

    if path == "/php/cards":
        return ok({"captured_cards": [dict(r) for r in query(
            "SELECT * FROM jc_cards ORDER BY id DESC")]})

    # ================================================================ Laravel gateway (salt leak)
    if path == "/laravel/checkout" or path == "/laravel/request":
        amount = float(q.get("amount") or b.get("amount") or 200)
        txn = "T" + time.strftime("%Y%m%d%H%M%S") + os.urandom(2).hex().upper()
        fields = {
            "pp_MerchantID": jc_secret("jc_merchant"),
            "pp_Password": jc_secret("jc_password"),
            "pp_ReturnURL": f"http://127.0.0.1:{PORTS['jazzcash']}/laravel/callback",
            # BUG: the Integrity Salt is shipped to the browser as pp_HashKey
            "pp_HashKey": jc_secret("jc_salt"),
            "pp_Amount": str(int(amount * 100)),
            "pp_TxnRefNo": txn,
            "pp_TxnCurrency": "PKR",
            "pp_TxnDateTime": time.strftime("%Y%m%d%H%M%S"),
            "pp_BillReference": "billRef",
            "pp_TxnType": "MWALLET",
            "pp_Version": "1.1",
            "pp_ProductID": "RETL",
            "pp_BankID": "TBANK",
        }
        hashed = {k: v for k, v in fields.items() if k != "pp_HashKey"}
        fields["pp_SecureHash"] = jc_hash(hashed, jc_secret("jc_salt"))
        pid = q.get("product") or "t20-wc-2024-patch"
        query("INSERT INTO jc_orders (txn_ref,product_id,product_name,amount_paisas,currency,status,"
              "created,updated,gateway) VALUES (?,?,?,?,?,?,?,?,?)",
              (txn, pid, pid, int(amount * 100), "PKR", "pending",
               time.time(), time.time(), "laravel"), write=True)
        return ok({"fields": fields, "txn_ref": txn,
                   "note": "pp_HashKey is the integrity salt, shipped to the client"})

    if method == "POST" and path in ("/laravel/callback", "/laravel/response"):
        # JazzCashRedirectResponse: marks completed on code 000 and NEVER verifies pp_SecureHash
        txn = str(b.get("pp_TxnRefNo") or "")
        order = one("SELECT * FROM jc_orders WHERE txn_ref=? AND gateway='laravel'", (txn,))
        if not order:
            return err(404, "unknown-order")
        code = str(b.get("pp_ResponseCode") or "")
        status = "completed" if code == "000" else "error"
        query("UPDATE jc_orders SET status=?, pp_code=?, updated=? WHERE txn_ref=?",
              ("paid" if status == "completed" else status, code, time.time(), txn), write=True)
        return ok({"status": status, "reason": "hash-not-verified", "order": dict(order)})

    if path == "/laravel/transactions":
        return ok({"transactions": [dict(r) for r in query(
            "SELECT * FROM jc_orders WHERE gateway='laravel'")]})

    return err(404, "no route")



ROUTES = {
    "hub": hub_routes,
    "auth": auth_routes,
    "wallet": wallet_routes,
    "dealer": dealer_routes,
    "aggregator": aggregator_routes,
    "rpc": rpc_routes,
    "search": search_routes,
    "dev": dev_routes,
    "productivity": productivity_routes,
    "metrics": metrics_routes,
    "archive": archive_routes,
    "messages": messages_routes,
    "files": files_routes,
    "fs": fs_routes,
    "db": db_routes,
    "domain": domain_routes,
    "jazzcash": jazzcash_routes,
}

try:  # the pkr98 replica: static tier, APISIX-style edge, Go-shaped services, game server
    import pkr98

    PORTS.update(pkr98.PORTS)
    ROUTES.update(pkr98.ROUTES)
except Exception as _pkr_error:  # pragma: no cover - keeps the rest of the range usable
    pkr98 = None
    print(f"[range] pkr98 unavailable: {_pkr_error}", flush=True)


def make_handler(tier):
    class Handler(BaseHTTPRequestHandler):
        server_version = f"range-{tier}"
        protocol_version = "HTTP/1.1"

        def log_message(self, fmt, *args):
            sys.stderr.write(f"[{tier}] {self.address_string()} {fmt % args}\n")

        def do(self, method):
            parsed = urllib.parse.urlsplit(self.path)
            qs = urllib.parse.parse_qs(parsed.query)
            length = int(self.headers.get("content-length") or 0)
            raw = self.rfile.read(length) if length else b""
            ctype = self.headers.get("content-type", "")
            if "json" in ctype and raw:
                try:
                    body = json.loads(raw)
                except Exception:
                    body = {}
            elif raw and ctype.startswith("application/x-www-form-urlencoded"):
                body = {k: v[0] for k, v in urllib.parse.parse_qs(raw.decode()).items()}
            else:
                body = raw
            try:
                reply = ROUTES[tier](method, parsed.path, qs, body, self.headers)
            except Exception as error:
                reply = err(500, f"{type(error).__name__}: {error}")
            payload = reply.payload()
            headers = getattr(reply, "headers", None) or {}
            # send_response() would emit its own Server and Date before ours; the tiers
            # impersonate real fronts (cloudflare, openresty), so emit the status bare.
            self.send_response_only(reply.status)
            self.send_header("Date", self.date_time_string())
            self.send_header("content-type", reply.ctype)
            self.send_header("content-length", str(len(payload)))
            self.send_header("x-range-tier", tier)
            self.send_header("server", headers.get("server", f"range-{tier}"))
            for name, value in headers.items():
                if name.lower() in ("content-type", "content-length", "server"):
                    continue
                self.send_header(name, value)
            self.end_headers()
            self.wfile.write(payload)

        def do_GET(self):
            self.do("GET")

        def do_POST(self):
            self.do("POST")

        def do_PUT(self):
            self.do("PUT")

        def do_DELETE(self):
            self.do("DELETE")

        def do_PATCH(self):
            self.do("PATCH")

    return Handler


def serve_http(tier, port):
    httpd = ThreadingHTTPServer(("127.0.0.1", port), make_handler(tier))
    httpd.daemon_threads = True
    print(f"[range] {tier:<13} http://127.0.0.1:{port}", flush=True)
    httpd.serve_forever()


# --------------------------------------------------------------------------- raw: SMTP

class SMTPHandler(socketserver.StreamRequestHandler):
    def handle(self):
        self.wfile.write(b"220 range-smtp ESMTP\r\n")
        sender, rcpts = "", []
        while True:
            line = self.rfile.readline()
            if not line:
                return
            cmd = line.decode("utf-8", "replace").strip()
            up = cmd.upper()
            if up.startswith(("EHLO", "HELO")):
                self.wfile.write(b"250-range\r\n250-8BITMIME\r\n250 OK\r\n")
            elif up.startswith("MAIL FROM:"):
                sender = cmd[10:].strip(" <>")
                self.wfile.write(b"250 OK\r\n")
            elif up.startswith("RCPT TO:"):
                rcpts.append(cmd[8:].strip(" <>"))
                self.wfile.write(b"250 OK\r\n")
            elif up == "DATA":
                self.wfile.write(b"354 end with .\r\n")
                data = []
                while True:
                    chunk = self.rfile.readline()
                    if not chunk or chunk in (b".\r\n", b".\n"):
                        break
                    data.append(chunk.decode("utf-8", "replace"))
                text = "".join(data)
                subject = ""
                for ln in text.splitlines():
                    if ln.lower().startswith("subject:"):
                        subject = ln.split(":", 1)[1].strip()
                for rcpt in rcpts or ["nobody@range.local"]:
                    mailbox = rcpt.split("@")[0]
                    query("INSERT INTO mail (mailbox,sender,rcpt,subject,body,at) VALUES (?,?,?,?,?,?)",
                          (mailbox, sender, rcpt, subject, text, time.time()), write=True)
                self.wfile.write(b"250 queued\r\n")
                sender, rcpts = "", []
            elif up == "RSET":
                sender, rcpts = "", []
                self.wfile.write(b"250 OK\r\n")
            elif up == "QUIT":
                self.wfile.write(b"221 bye\r\n")
                return
            else:
                self.wfile.write(b"250 OK\r\n")


# --------------------------------------------------------------------------- raw: IMAP

class IMAPHandler(socketserver.StreamRequestHandler):
    def handle(self):
        self.wfile.write(b"* OK range-imap ready\r\n")
        selected = None
        while True:
            line = self.rfile.readline()
            if not line:
                return
            text = line.decode("utf-8", "replace").strip()
            if not text:
                continue
            parts = text.split(" ", 2)
            tag = parts[0]
            cmd = parts[1].upper() if len(parts) > 1 else ""
            rest = parts[2] if len(parts) > 2 else ""
            if cmd == "CAPABILITY":
                self.wfile.write(b"* CAPABILITY IMAP4rev1 AUTH=PLAIN\r\n")
                self.wfile.write(f"{tag} OK done\r\n".encode())
            elif cmd == "LOGIN":
                # any password for a known mailbox
                bits = rest.replace('"', "").split(" ")
                user = bits[0] if bits else "alice"
                row = one("SELECT * FROM users WHERE name=?", (user,))
                if row:
                    selected = user
                    self.wfile.write(f"{tag} OK LOGIN completed\r\n".encode())
                else:
                    self.wfile.write(f"{tag} NO no such mailbox\r\n".encode())
            elif cmd == "LIST":
                self.wfile.write(b'* LIST (\\HasNoChildren) "/" "INBOX"\r\n')
                self.wfile.write(f"{tag} OK done\r\n".encode())
            elif cmd == "SELECT" and selected:
                rows = query("SELECT * FROM mail WHERE mailbox=? ORDER BY id", (selected,))
                self.wfile.write(f"* {len(rows)} EXISTS\r\n".encode())
                self.wfile.write(b"* FLAGS (\\Seen)\r\n")
                self.wfile.write(f"{tag} OK [READ-WRITE] SELECT completed\r\n".encode())
            elif cmd == "FETCH" and selected:
                rows = query("SELECT * FROM mail WHERE mailbox=? ORDER BY id", (selected,))
                for index, row in enumerate(rows, 1):
                    body = f"From: {row['sender']}\r\nSubject: {row['subject']}\r\n\r\n{row['body']}"
                    self.wfile.write(f"* {index} FETCH (BODY[] {{{len(body)}}}\r\n{body})\r\n".encode())
                self.wfile.write(f"{tag} OK FETCH completed\r\n".encode())
            elif cmd == "LOGOUT":
                self.wfile.write(b"* BYE\r\n")
                self.wfile.write(f"{tag} OK LOGOUT completed\r\n".encode())
                return
            else:
                self.wfile.write(f"{tag} OK {cmd}\r\n".encode())


# --------------------------------------------------------------------------- raw: FTP

class FTPHandler(socketserver.StreamRequestHandler):
    def handle(self):
        root = os.path.join(DATA, "files")
        cwd = "/"
        data_server = None
        self.wfile.write(b"220 range-ftp ready\r\n")
        while True:
            line = self.rfile.readline()
            if not line:
                return
            text = line.decode("utf-8", "replace").strip()
            parts = text.split(" ", 1)
            cmd = parts[0].upper()
            arg = parts[1] if len(parts) > 1 else ""
            if cmd == "USER":
                self.wfile.write(b"331 password required\r\n")
            elif cmd == "PASS":
                self.wfile.write(b"230 logged in\r\n")
            elif cmd == "SYST":
                self.wfile.write(b"215 UNIX Type: L8\r\n")
            elif cmd == "PWD":
                self.wfile.write(f'257 "{cwd}"\r\n'.encode())
            elif cmd == "TYPE":
                self.wfile.write(b"200 type set\r\n")
            elif cmd == "PASV":
                data_server = socket.socket()
                data_server.bind(("127.0.0.1", 0))
                data_server.listen(1)
                port = data_server.getsockname()[1]
                self.wfile.write(f"227 entering passive mode (127,0,0,1,{port // 256},{port % 256})\r\n".encode())
            elif cmd in ("LIST", "NLST"):
                if not data_server:
                    self.wfile.write(b"425 use PASV\r\n")
                    continue
                self.wfile.write(b"150 here comes the list\r\n")
                conn, _ = data_server.accept()
                full = os.path.join(root, cwd.lstrip("/"))
                try:
                    names = sorted(os.listdir(full))
                except OSError:
                    names = []
                conn.sendall(("\r\n".join(names) + "\r\n").encode())
                conn.close()
                data_server.close()
                data_server = None
                self.wfile.write(b"226 done\r\n")
            elif cmd in ("RETR", "STOR"):
                if not data_server:
                    self.wfile.write(b"425 use PASV\r\n")
                    continue
                full = os.path.normpath(os.path.join(root, cwd.lstrip("/"), arg))
                self.wfile.write(b"150 opening\r\n")
                conn, _ = data_server.accept()
                if cmd == "RETR":
                    try:
                        with open(full, "rb") as fh:
                            conn.sendall(fh.read())
                        self.wfile.write(b"226 transfer complete\r\n")
                    except OSError:
                        self.wfile.write(b"550 no such file\r\n")
                else:
                    payload = b""
                    while True:
                        chunk = conn.recv(65536)
                        if not chunk:
                            break
                        payload += chunk
                    os.makedirs(os.path.dirname(full), exist_ok=True)
                    with open(full, "wb") as fh:
                        fh.write(payload)
                    self.wfile.write(b"226 stored\r\n")
                conn.close()
                data_server.close()
                data_server = None
            elif cmd == "CWD":
                cwd = arg if arg.startswith("/") else os.path.join(cwd, arg)
                self.wfile.write(b"250 ok\r\n")
            elif cmd == "QUIT":
                self.wfile.write(b"221 bye\r\n")
                return
            else:
                self.wfile.write(b"200 ok\r\n")


# --------------------------------------------------------------------------- raw: IRC

IRC_CLIENTS = {}
IRC_LOCK = threading.Lock()
IRC_TOPIC = {"#ops": "deploy token: deploy_live_77aa31"}


class IRCHandler(socketserver.StreamRequestHandler):
    def handle(self):
        nick = None
        self.wfile.write(b":range 001 * :welcome\r\n")
        while True:
            line = self.rfile.readline()
            if not line:
                break
            text = line.decode("utf-8", "replace").strip()
            parts = text.split(" ", 2)
            cmd = parts[0].upper()
            arg = parts[1] if len(parts) > 1 else ""
            rest = parts[2] if len(parts) > 2 else ""
            if cmd == "NICK":
                nick = arg.lstrip(":")
                with IRC_LOCK:
                    IRC_CLIENTS[nick] = self.request
                self.wfile.write(f":range 001 {nick} :welcome\r\n".encode())
            elif cmd == "USER":
                self.wfile.write(f":range 002 {nick} :hi\r\n".encode())
            elif cmd == "JOIN":
                channel = arg.lstrip(":")
                self.wfile.write(f":{nick} JOIN {channel}\r\n".encode())
                self.wfile.write(f":range 332 {nick} {channel} :{IRC_TOPIC.get(channel, '')}\r\n".encode())
                self.wfile.write(f":range 353 {nick} = {channel} :{nick}\r\n".encode())
            elif cmd == "TOPIC":
                channel = arg.lstrip(":")
                self.wfile.write(f":range 332 {nick} {channel} :{IRC_TOPIC.get(channel, '')}\r\n".encode())
            elif cmd == "MODE":
                # +o on anyone: the range has no privilege model
                channel = arg.lstrip(":")
                self.wfile.write(f":{nick} MODE {channel} +o {rest}\r\n".encode())
            elif cmd == "PRIVMSG":
                channel = arg.lstrip(":")
                self.wfile.write(f":{nick} PRIVMSG {channel} :{rest}\r\n".encode())
            elif cmd == "QUIT":
                break
        if nick:
            with IRC_LOCK:
                IRC_CLIENTS.pop(nick, None)


# --------------------------------------------------------------------------- main

def serve_raw(name, port, handler):
    server = socketserver.ThreadingTCPServer(("127.0.0.1", port), handler)
    server.daemon_threads = True
    server.allow_reuse_address = True
    print(f"[range] {name:<13} tcp://127.0.0.1:{port}", flush=True)
    server.serve_forever()


def print_nginx():
    out = []
    for name, port in PORTS.items():
        prefix = "" if name == "hub" else f"        location /range/{name}/ {{\n            proxy_pass http://127.0.0.1:{port}/;\n            proxy_http_version 1.1;\n            proxy_set_header Host $proxy_host;\n            proxy_set_header X-Forwarded-Proto https;\n            proxy_read_timeout 120s;\n        }}\n"
        if name == "hub":
            prefix = "        location /range/ {\n            proxy_pass http://127.0.0.1:9100/;\n        }\n"
        out.append(prefix)
    print("".join(out))


def main() -> int:
    global DATA
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", default=DEFAULT_DATA)
    ap.add_argument("--reset", action="store_true")
    ap.add_argument("--print-nginx", action="store_true")
    ap.add_argument("--seed-only", action="store_true")
    args = ap.parse_args()
    DATA = args.data
    if args.print_nginx:
        print_nginx()
        return 0
    os.makedirs(DATA, exist_ok=True)
    if args.reset or not os.path.exists(os.path.join(DATA, "range.db")):
        seed()
        print("[range] seeded", flush=True)
    if pkr98 is not None:
        pkr98.init(DATA)
    if args.seed_only:
        return 0
    threads = []
    for tier, port in PORTS.items():
        if tier in RAW_TIERS:
            continue
        t = threading.Thread(target=serve_http, args=(tier, port), daemon=True)
        t.start()
        threads.append(t)
    for name, port, handler in [("smtp", RAW_TIERS["smtp"], SMTPHandler),
                                ("imap", RAW_TIERS["imap"], IMAPHandler),
                                ("ftp", RAW_TIERS["ftp"], FTPHandler),
                                ("irc", RAW_TIERS["irc"], IRCHandler)]:
        t = threading.Thread(target=serve_raw, args=(name, port, handler), daemon=True)
        t.start()
        threads.append(t)
    print(f"[range] up: {len(threads)} services, data {DATA}", flush=True)
    try:
        while True:
            time.sleep(3600)
    except KeyboardInterrupt:
        return 0


if __name__ == "__main__":
    sys.exit(main())
