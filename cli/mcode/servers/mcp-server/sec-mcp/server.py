#!/usr/bin/env python3
"""sec-mcp — pure-Rust security binaries as MCP tools.

Exposes the vendored Rust tools in mcode/crates as MCP tools over stdio:
  sec_portscan  -> rustscan  2.4.1   (GPL-3.0)
  sec_dirb      -> feroxbuster 2.14  (MIT)
  sec_fuzz      -> rustbuster 3.0.3  (GPL-3.0)  dir/fuzz/vhost/dns/tilde
  sec_params    -> x8 4.3.1          (GPL-3.0-or-later)
  sec_netcat    -> rcat 3.0.0        (GPL-3.0)
  sec_dnsq      -> dog 0.2.0-pre     (MIT)
  sec_subdomains-> findomain         (GPL-3.0)
  sec_ws        -> websocat 1.14.2   (MIT)
  sec_sniff     -> sniffglue 0.16.2  (GPL-3.0, needs cap_net_raw)
  sec_brute    -> authoscope 0.9.0  (GPL-3.0)
  sec_http      -> built-in HTTP client (method/headers/body, status+headers+body)
  sec_db        -> built-in SQL/Redis client (mysql, sqlite, redis; writes gated)
  sec_pkr_stack -> pkr_stack_stack driver (start/stop/status/seed/fund/balance/token)
  sec_edge      -> azfront, Front Door-style edge in front of the replica (start/stop/status/routes)
  sec_xampp     -> lampp, the XAMPP lab stack (start/stop/status/restart/reset/sql/probe)

Binaries are looked up in ~/.mcode/bin first, then in the build tree.
Output is capped; every call is a real subprocess, no mocks.
"""
import base64
import json
import os
import shutil
import socket
import sqlite3
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

BIN_DIRS = [
    os.path.expanduser("~/.mcode/bin"),
    "/home/roxy/mcode/mcode/crates/RustScan/target/release",
    "/home/roxy/mcode/mcode/crates/feroxbuster/target/release",
    "/home/roxy/mcode/mcode/crates/rustbuster/target/release",
    "/home/roxy/mcode/mcode/crates/dog/target/release",
    "/home/roxy/mcode/mcode/crates/findomain/target/release",
    "/home/roxy/mcode/mcode/crates/websocat/target/release",
    "/home/roxy/mcode/mcode/crates/sniffglue/target/release",
    "/home/roxy/mcode/mcode/crates/badtouch/target/release",
    "/home/roxy/mcode/mcode/crates/x8/target/release",
    "/home/roxy/mcode/mcode/crates/rustcat/target/release",
]
CAP = 20000


def find(name):
    if os.sep in name:
        return name if os.path.isfile(name) and os.access(name, os.X_OK) else None
    for d in BIN_DIRS:
        p = os.path.join(d, name)
        if os.path.isfile(p) and os.access(p, os.X_OK):
            return p
    return shutil.which(name)


def run(argv, timeout, stdin_data=None):
    exe = find(argv[0])
    if not exe:
        return False, f"{argv[0]}: binary not found"
    try:
        p = subprocess.run([exe] + argv[1:], input=stdin_data, timeout=timeout,
                           capture_output=True, text=True, errors="replace")
        out = (p.stdout or "") + (("\n[stderr]\n" + p.stderr) if p.stderr else "")
        out = out.strip() or f"(no output, exit {p.returncode})"
        if len(out) > CAP:
            out = out[:CAP] + f"\n... [{len(out)-CAP} bytes truncated]"
        return p.returncode == 0, out
    except subprocess.TimeoutExpired as e:
        got = (e.stdout or b"")
        if isinstance(got, bytes):
            got = got.decode("utf-8", "replace")
        return False, f"timeout after {timeout}s\n{got[:2000]}"
    except Exception as e:  # noqa: BLE001
        return False, f"{type(e).__name__}: {e}"


TOOLS = [
    {
        "name": "sec_portscan",
        "description": "TCP port scan with rustscan (pure Rust, uses nmap only to pretty-print results). "
                       "target may be one host, a CIDR or a comma list. ports is a rustscan range/list.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "target": {"type": "string", "description": "host, IP, CIDR or comma list"},
                "ports": {"type": "string", "description": "e.g. 22,80,443 or 1-1024 (default 1-65535)"},
                "batch": {"type": "integer", "description": "batch size (default 4500)"},
                "timeout_s": {"type": "integer", "description": "hard timeout (default 120)"},
            },
            "required": ["target"],
        },
    },
    {
        "name": "sec_dirb",
        "description": "Content/directory discovery with feroxbuster (pure Rust). Streams found paths; "
                       "wordlist defaults to /usr/share/dirb/wordlists/common.txt.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {"type": "string"},
                "wordlist": {"type": "string"},
                "extensions": {"type": "string", "description": "e.g. php,html,js"},
                "depth": {"type": "integer", "description": "recursion depth (default 1)"},
                "timeout_s": {"type": "integer", "description": "hard timeout (default 180)"},
            },
            "required": ["url"],
        },
    },
    {
        "name": "sec_fuzz",
        "description": "rustbuster 3.0.3 (pure Rust multi-mode brute forcer). mode=dir enumerates paths under url; "
                       "mode=fuzz replaces the FUZZ keyword in body/header values and sends one request per word "
                       "(use for credential/parameter fuzzing); mode=vhost brute-forces Host headers for domain; "
                       "mode=dns brute-forces subdomains of domain; mode=tilde scans IIS 8.3 short names. "
                       "Every request is real HTTP. Output is the tool's stdout.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "mode": {"type": "string", "enum": ["dir", "fuzz", "vhost", "dns", "tilde"], "description": "default dir"},
                "url": {"type": "string", "description": "target URL (dir/fuzz/vhost/tilde)"},
                "domain": {"type": "string", "description": "base domain (dns: e.g. example.com; vhost: Host suffix)"},
                "wordlist": {"type": "string", "description": "default /usr/share/dirb/wordlists/common.txt"},
                "method": {"type": "string", "description": "HTTP method (dir/fuzz/vhost, default GET)"},
                "headers": {"type": "array", "items": {"type": "string"}, "description": "extra headers as 'Name: value'"},
                "body": {"type": "string", "description": "request body; FUZZ is the substitution keyword (fuzz mode)"},
                "extensions": {"type": "string", "description": "dir mode: e.g. php,html,js"},
                "threads": {"type": "integer", "description": "concurrent requests (default 10)"},
                "include_status": {"type": "string", "description": "comma list of status codes to keep"},
                "ignore_status": {"type": "string", "description": "comma list of status codes to drop (default 404)"},
                "include_string": {"type": "array", "items": {"type": "string"}, "description": "keep responses containing these"},
                "ignore_string": {"type": "array", "items": {"type": "string"}, "description": "drop responses containing these"},
                "timeout_s": {"type": "integer", "description": "hard timeout (default 180)"},
            },
            "required": ["mode"],
        },
    },
    {
        "name": "sec_params",
        "description": "Hidden-parameter discovery with x8 (pure Rust). Give a URL that already has at "
                       "least one query parameter; x8 replays it with learned/permuted parameter sets.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": "full URL including ?a=b"},
                "method": {"type": "string", "enum": ["GET", "POST"]},
                "timeout_s": {"type": "integer", "description": "hard timeout (default 120)"},
            },
            "required": ["url"],
        },
    },
    {
        "name": "sec_netcat",
        "description": "Raw TCP client with rcat (pure Rust): connect, optionally send data, capture the "
                       "reply. Useful for banner grabs and line protocols (HTTP, Redis, SMTP, ...).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "host": {"type": "string"},
                "port": {"type": "integer"},
                "data": {"type": "string", "description": "bytes to send; \\n and \\r are unescaped"},
                "timeout_s": {"type": "integer", "description": "hard timeout (default 10)"},
            },
            "required": ["host", "port"],
        },
    },
    {
        "name": "sec_dnsq",
        "description": "DNS query with dog (pure Rust): A/AAAA/MX/TXT/NS/SOA/CNAME/SRV/CAA/ANY, optional "
                       "custom nameserver or DoH. Prints the answer section like dig.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "domain": {"type": "string"},
                "type": {"type": "string", "description": "record type, default A"},
                "nameserver": {"type": "string", "description": "e.g. 1.1.1.1 or @1.1.1.1"},
                "json": {"type": "boolean", "description": "raw JSON output"},
                "timeout_s": {"type": "integer", "description": "default 20"},
            },
            "required": ["domain"],
        },
    },
    {
        "name": "sec_subdomains",
        "description": "Passive subdomain enumeration with findomain (pure Rust). Queries the public "
                       "certificate-transparency/data sources and prints resolved subdomains.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "target": {"type": "string", "description": "root domain"},
                "quiet": {"type": "boolean", "description": "only subdomains on stdout (default true)"},
                "timeout_s": {"type": "integer", "description": "default 180"},
            },
            "required": ["target"],
        },
    },
    {
        "name": "sec_ws",
        "description": "WebSocket client with websocat (pure Rust). Connects, optionally sends one message, "
                       "prints received frames. Use wss:// for TLS.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": "ws:// or wss:// URL"},
                "message": {"type": "string", "description": "one message to send (default none)"},
                "headers": {"type": "array", "items": {"type": "string"}, "description": "'Name: value'"},
                "insecure": {"type": "boolean", "description": "skip TLS verification"},
                "timeout_s": {"type": "integer", "description": "default 30"},
            },
            "required": ["url"],
        },
    },
    {
        "name": "sec_sniff",
        "description": "Packet capture/dissection with sniffglue (pure Rust, needs cap_net_raw which is set "
                       "on the binary). Capture live from a device or read a pcap with read=true.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "device": {"type": "string", "description": "interface (e.g. eth0, wlan0, lo) or pcap path"},
                "read": {"type": "boolean", "description": "treat device as a pcap file"},
                "json": {"type": "boolean", "description": "JSON output"},
                "promisc": {"type": "boolean"},
                "verbose": {"type": "integer", "description": "0-4 filter verbosity"},
                "threads": {"type": "integer", "description": "parser threads"},
                "timeout_s": {"type": "integer", "description": "default 20"},
            },
            "required": ["device"],
        },
    },
    {
        "name": "sec_brute",
        "description": "Credential testing with authoscope (pure Rust, Lua scripts): dict (users x passwords), "
                       "combo (combolist), enum (account existence), run (single pair), fsck.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "mode": {"type": "string", "enum": ["dict", "combo", "enum", "run", "fsck"], "description": "default dict"},
                "users": {"type": "string", "description": "username wordlist path (dict/enum)"},
                "passwords": {"type": "string", "description": "password wordlist path (dict)"},
                "script": {"type": "string", "description": "Lua script path"},
                "files": {"type": "array", "items": {"type": "string"}, "description": "positional paths (combo/fsck/run)"},
                "user": {"type": "string", "description": "run mode username"},
                "password": {"type": "string", "description": "run mode password"},
                "workers": {"type": "integer", "description": "concurrency, default 16"},
                "output": {"type": "string", "description": "write results to this file"},
                "timeout_s": {"type": "integer", "description": "default 300"},
            },
            "required": ["mode"],
        },
    },
    {
        "name": "sec_http",
        "description": "HTTP request tool with no browser: any method, headers, cookies, body, optional JSON. "
                       "Returns status line, response headers and the body (capped). Follows redirects unless "
                       "follow=false. This is the tool for API probing/replay (replace bash+curl).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {"type": "string"},
                "method": {"type": "string", "description": "GET/POST/PUT/PATCH/DELETE/HEAD (default GET)"},
                "headers": {"type": "array", "items": {"type": "string"}, "description": "'Name: value'"},
                "body": {"type": "string", "description": "raw request body"},
                "json": {"type": "object", "description": "JSON body (sets content-type)"},
                "follow": {"type": "boolean", "description": "follow redirects (default true)"},
                "insecure": {"type": "boolean", "description": "skip TLS verification"},
                "timeout_s": {"type": "integer", "description": "default 30"},
            },
            "required": ["url"],
        },
    },
    {
        "name": "sec_db",
        "description": "Database client: mysql (pymysql), sqlite (stdlib), redis (redis-py). Reads by default; "
                       "mutations require write=true and are returned with the affected row count. Use it to "
                       "inspect a ledger and, where authorised, write to it (balance snapshot is the caller's job).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "kind": {"type": "string", "enum": ["mysql", "sqlite", "redis"]},
                "target": {"type": "string", "description": "host:port, or a file path for sqlite"},
                "user": {"type": "string"},
                "password": {"type": "string"},
                "database": {"type": "string"},
                "query": {"type": "string", "description": "SQL statement or redis command"},
                "write": {"type": "boolean", "description": "allow a mutation (default false)"},
                "timeout_s": {"type": "integer", "description": "default 20"},
            },
            "required": ["kind", "query"],
        },
    },
    {
        "name": "sec_pkr_stack",
        "description": "Control the local seven-tier pkr98 replica (real HMAC + SQLite ledgers): "
                       "start/stop/restart/status/seed/fund/drain/balance/token.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "action": {"type": "string", "enum": ["start", "stop", "restart", "status", "seed", "fund", "drain", "balance", "token"]},
                "user": {"type": "string", "description": "default rox_demo"},
                "cents": {"type": "integer", "description": "amount for seed/fund/drain"},
                "timeout_s": {"type": "integer", "description": "default 120"},
            },
            "required": ["action"],
        },
    },
    {
        "name": "sec_edge",
        "description": "Front Door-style edge (azfront) in front of the local pkr-stack replica: host-based routing, "
                       "AFD header injection, WebSocket passthrough. Actions: start/stop/status/routes. "
                       "Defaults to 127.0.0.1:18088 with the pkr898.local routing table.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "action": {"type": "string", "enum": ["start", "stop", "status", "routes"]},
                "listen": {"type": "string", "description": "default 127.0.0.1:18088"},
                "routes": {"type": "array", "items": {"type": "string"},
                           "description": "extra 'host=upstream' entries"},
                "default": {"type": "string", "description": "upstream when no host matches"},
                "timeout_s": {"type": "integer", "description": "default 15"},
            },
            "required": ["action"],
        },
    },
    {
        "name": "sec_xampp",
        "description": "Drive the XAMPP lab stack (servers/xampp): Apache-style httpd with a PHP "
                       "engine + MariaDB-style mysqld on 127.0.0.1:3306/33061. actions: start, stop, "
                       "status, restart, reset (wipe datadir, seed re-imports), sql (run one "
                       "statement against the console, db defaults to jazzcash_db), probe "
                       "(HTTP GET a path and return the body). The lab accepts any MySQL "
                       "credentials; the shop app under /shop/ ships period-correct flaws.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "action": {"type": "string",
                           "description": "start|stop|status|restart|reset|sql|probe"},
                "sql": {"type": "string", "description": "statement for action=sql"},
                "db": {"type": "string", "description": "database for action=sql (default jazzcash_db)"},
                "path": {"type": "string", "description": "URL path for action=probe (default /)"},
                "timeout_s": {"type": "integer", "description": "hard timeout (default 120)"},
            },
            "required": ["action"],
        },
    },
    {
        "name": "sec_tools",
        "description": "Report the vendored Rust security binaries, their versions and paths.",
        "inputSchema": {"type": "object", "properties": {}},
    },
]


def http_request(args):
    url = args["url"]
    method = (args.get("method") or "GET").upper()
    headers = {}
    for h in args.get("headers") or []:
        if ":" in h:
            k, v = h.split(":", 1)
            headers[k.strip()] = v.strip()
    data = None
    if args.get("json") is not None:
        data = json.dumps(args["json"]).encode()
        headers.setdefault("Content-Type", "application/json")
    elif args.get("body") is not None:
        data = str(args["body"]).encode()

    class NoRedirect(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, *a, **k):
            return None

    handlers = []
    if not args.get("follow", True):
        handlers.append(NoRedirect())
    if args.get("insecure"):
        import ssl
        handlers.append(urllib.request.HTTPSHandler(context=ssl._create_unverified_context()))
    opener = urllib.request.build_opener(*handlers)
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    try:
        resp = opener.open(req, timeout=float(args.get("timeout_s", 30)))
        status, hdrs, body = resp.status, resp.headers, resp.read()
    except urllib.error.HTTPError as e:
        status, hdrs, body = e.code, e.headers, e.read()
    except urllib.error.URLError as e:
        return False, f"URLError: {e.reason}"
    except Exception as e:  # noqa: BLE001
        return False, f"{type(e).__name__}: {e}"
    text = body.decode("utf-8", "replace")
    out = [f"HTTP {status} {getattr(hdrs, 'reason', '')}".rstrip(), "--- headers ---"]
    for k, v in hdrs.items():
        out.append(f"{k}: {v}")
    out.append("--- body ---")
    out.append(text)
    s = "\n".join(out)
    if len(s) > CAP:
        s = s[:CAP] + f"\n... [{len(s)-CAP} bytes truncated]"
    return True, s


def db_call(args):
    kind = (args.get("kind") or "").lower()
    q = (args.get("query") or "").strip()
    write = bool(args.get("write"))
    timeout = int(args.get("timeout_s", 20))
    if not q:
        return False, "query is required"
    first = q.split(None, 1)[0].lower()
    read_sql = first in ("select", "show", "desc", "describe", "explain", "with", "pragma")
    if kind == "sqlite":
        path = args.get("target") or ":memory:"
        try:
            con = sqlite3.connect(path, timeout=timeout)
            con.row_factory = sqlite3.Row
            if not write and not read_sql:
                return False, "refusing a non-read statement without write=true"
            cur = con.execute(q)
            if cur.description:
                cols = [d[0] for d in cur.description]
                rows = cur.fetchmany(200)
                out = [f"columns: {cols}", f"rows: {len(rows)} (max 200)"]
                for r in rows:
                    out.append(json.dumps({c: _jsonable(r[c]) for c in cols}, ensure_ascii=False))
                res = "\n".join(out)
            else:
                con.commit()
                res = f"ok, rowcount={cur.rowcount}"
            con.close()
            return True, res[:CAP]
        except Exception as e:  # noqa: BLE001
            return False, f"{type(e).__name__}: {e}"
    if kind == "mysql":
        try:
            import pymysql
            import pymysql.cursors
        except Exception as e:  # noqa: BLE001
            return False, f"pymysql missing: {e}"
        target = args.get("target") or "127.0.0.1:3306"
        host, _, port = target.partition(":")
        try:
            con = pymysql.connect(host=host, port=int(port or 3306),
                                  user=args.get("user") or "root",
                                  password=args.get("password") or "",
                                  database=args.get("database") or None,
                                  connect_timeout=timeout, read_timeout=timeout,
                                  write_timeout=timeout,
                                  cursorclass=pymysql.cursors.DictCursor)
            with con.cursor() as cur:
                cur.execute(q)
                if cur.description:
                    rows = cur.fetchmany(200)
                    res = f"rows: {len(rows)} (max 200)\n" + "\n".join(
                        json.dumps(r, ensure_ascii=False, default=str) for r in rows)
                else:
                    if write:
                        con.commit()
                    res = f"ok, rowcount={cur.rowcount}"
            con.close()
            return True, res[:CAP]
        except Exception as e:  # noqa: BLE001
            return False, f"{type(e).__name__}: {e}"
    if kind == "redis":
        try:
            import redis
        except Exception as e:  # noqa: BLE001
            return False, f"redis missing: {e}"
        target = args.get("target") or "127.0.0.1:6379"
        host, _, port = target.partition(":")
        try:
            r = redis.Redis(host=host, port=int(port or 6379),
                            password=args.get("password") or None,
                            db=int(args.get("database") or 0),
                            socket_timeout=timeout, decode_responses=True)
            verbs = q.split()
            writer = {"SET", "SETEX", "PSETEX", "DEL", "UNLINK", "INCR", "DECR", "INCRBY", "DECRBY",
                      "HSET", "HMSET", "HDEL", "LPUSH", "RPUSH", "LPOP", "RPOP", "SADD", "SREM",
                      "ZADD", "ZREM", "EXPIRE", "PERSIST", "FLUSHDB", "FLUSHALL", "RENAME", "APPEND"}
            if verbs and verbs[0].upper() in writer and not write:
                return False, f"refusing write command {verbs[0]} without write=true"
            res = r.execute_command(*verbs)
            return True, json.dumps(res, ensure_ascii=False, default=str)[:CAP]
        except Exception as e:  # noqa: BLE001
            return False, f"{type(e).__name__}: {e}"
    return False, f"unknown db kind {kind}"


EDGE_PID = os.path.expanduser("~/.local/state/mcode/azfront.pid")
EDGE_LOG = os.path.expanduser("~/.local/state/mcode/azfront.log")


def _edge_health(listen):
    host, _, port = listen.rpartition(":")
    if host in ("", "0.0.0.0", "[::]"):
        host = "127.0.0.1"
    try:
        with urllib.request.urlopen(
            f"http://{host}:{port}/__edge/health", timeout=1.5
        ) as r:
            return True, r.read(400).decode("utf-8", "replace")
    except Exception as e:
        return False, f"{type(e).__name__}: {e}"


def edge_call(args):
    action = args.get("action")
    exe = find("azfront")
    if not exe:
        return False, "azfront not found (build mcode/servers/web-server and install to ~/.mcode/bin)"
    listen = args.get("listen") or "127.0.0.1:18088"
    pid_path = EDGE_PID
    pid = None
    try:
        pid = int(open(pid_path).read().strip())
    except Exception:
        pid = None

    if action == "routes":
        return run([exe, "--print-routes"], int(args.get("timeout_s", 15)))

    if action == "status":
        up, detail = _edge_health(listen)
        return True, json.dumps({"listen": listen, "up": up, "pid": pid, "health": detail})

    if action == "stop":
        if pid:
            try:
                os.kill(pid, 15)
            except ProcessLookupError:
                pass
            try:
                os.unlink(pid_path)
            except FileNotFoundError:
                pass
        up, _ = _edge_health(listen)
        return True, json.dumps({"stopped": not up, "listen": listen})

    if action == "start":
        up, detail = _edge_health(listen)
        if up:
            return True, json.dumps({"already": True, "listen": listen, "health": detail})
        argv = [exe, "--listen", listen]
        for r in args.get("routes") or []:
            argv += ["--route", r]
        if args.get("default"):
            argv += ["--default", args["default"]]
        os.makedirs(os.path.dirname(EDGE_LOG), exist_ok=True)
        with open(EDGE_LOG, "ab") as log:
            p = subprocess.Popen(argv, stdout=log, stderr=log, start_new_session=True)
        with open(pid_path, "w") as f:
            f.write(str(p.pid))
        for _ in range(25):
            up, detail = _edge_health(listen)
            if up:
                return True, json.dumps({"started": True, "pid": p.pid, "listen": listen, "health": detail})
            time.sleep(0.1)
        return False, f"azfront pid {p.pid} did not answer on {listen}; see {EDGE_LOG}"

    return False, f"unknown action {action}"


LAMPP_PATHS = [
    os.path.expanduser("~/.mcode/bin/lampp"),
    os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(
        os.path.realpath(__file__)))), "xampp", "lampp"),
]


def find_lampp():
    for p in LAMPP_PATHS:
        if os.path.isfile(p) and os.access(p, os.X_OK):
            return p
    return shutil.which("lampp")


def xampp_call(args):
    action = args.get("action")
    exe = find_lampp()
    if not exe:
        return False, "lampp not found (servers/xampp/lampp; build the stack first)"
    timeout = int(args.get("timeout_s", 120))
    if action in ("start", "stop", "restart", "status", "reset"):
        argv = [exe, action]
        if action == "status" and args.get("json"):
            argv.append("--json")
        return run(argv, timeout)
    if action == "sql":
        stmt = args.get("sql") or ""
        argv = [exe, "sql", stmt]
        if args.get("db"):
            argv += ["--db", args["db"]]
        return run(argv, timeout)
    if action == "probe":
        return run([exe, "probe", args.get("path") or "/"], timeout)
    return False, f"unknown xampp action {action}"


def _jsonable(v):
    if isinstance(v, (bytes, bytearray)):
        return base64.b64encode(v).decode()
    return v


def call(name, args):
    if name == "sec_tools":
        rows = []
        for bin_, flag in (("rustscan", "--version"), ("feroxbuster", "--version"),
                           ("rustbuster", "--version"), ("x8", "--version"), ("rcat", "--version"),
                           ("dog", "--version"), ("findomain", "--version"),
                           ("websocat", "--version"), ("authoscope", "--version")):
            p = find(bin_)
            if not p:
                rows.append(f"{bin_:12s} MISSING")
                continue
            ok, out = run([bin_, flag], 15)
            rows.append(f"{bin_:12s} {os.path.basename(p):12s} {out.splitlines()[0] if out else ''}")
        p = find("sniffglue")
        rows.append(f"{'sniffglue':12s} {'sniffglue':12s} {'present' if p else 'MISSING'}")
        return True, "\n".join(rows)

    if name == "sec_dnsq":
        argv = ["dog", args["domain"], args.get("type") or "A"]
        if args.get("json"):
            argv.append("--json")
        if args.get("nameserver"):
            argv.append("@" + args["nameserver"].lstrip("@"))
        return run(argv, int(args.get("timeout_s", 20)))

    if name == "sec_subdomains":
        argv = ["findomain", "-t", args["target"], "-q"] if args.get("quiet", True) else ["findomain", "-t", args["target"]]
        return run(argv, int(args.get("timeout_s", 180)))

    if name == "sec_ws":
        argv = ["websocat", "-1"]
        if args.get("insecure"):
            argv.append("-k")
        for h in args.get("headers") or []:
            argv += ["-H", h]
        argv.append(args["url"])
        msg = args.get("message")
        data = (msg + "\n").encode() if msg else None
        return run(argv, int(args.get("timeout_s", 30)), stdin_data=data)

    if name == "sec_sniff":
        argv = ["sniffglue", "-n", str(args.get("threads", 1))]
        if args.get("read"):
            argv.append("-r")
        if args.get("json"):
            argv.append("-j")
        if args.get("promisc"):
            argv.append("-p")
        for _ in range(int(args.get("verbose", 0))):
            argv.append("-v")
        argv.append(args["device"])
        return run(argv, int(args.get("timeout_s", 20)))

    if name == "sec_brute":
        mode = args.get("mode") or "dict"
        argv = ["authoscope", "-n", str(args.get("workers", 16))]
        if args.get("output"):
            argv += ["-o", args["output"]]
        if mode == "dict":
            argv += ["dict", args["users"], args["passwords"]]
            if args.get("script"):
                argv.append(args["script"])
        elif mode == "combo":
            argv += ["combo", (args.get("files") or [args.get("users")])[0]]
            if args.get("script"):
                argv.append(args["script"])
        elif mode == "enum":
            argv += ["enum", args["users"]]
            if args.get("script"):
                argv.append(args["script"])
        elif mode == "run":
            argv += ["run", args["script"], args["user"]]
            if args.get("password"):
                argv.append(args["password"])
        elif mode == "fsck":
            argv += ["fsck", (args.get("files") or [args.get("users")])[0]]
        else:
            return False, f"unknown brute mode {mode}"
        return run(argv, int(args.get("timeout_s", 300)))

    if name == "sec_http":
        return http_request(args)

    if name == "sec_db":
        return db_call(args)

    if name == "sec_edge":
        return edge_call(args)

    if name == "sec_xampp":
        return xampp_call(args)

    if name == "sec_pkr_stack":
        action = args.get("action")
        exe = find(os.path.expanduser("~/.mcode/bin/pkr_stack_stack")) or find("pkr_stack_stack")
        if not exe:
            return False, "pkr_stack_stack not found"
        argv = [exe, action]
        if action in ("seed", "fund", "drain"):
            argv.append(args.get("user") or "rox_demo")
            if args.get("cents") is not None:
                argv.append(str(args["cents"]))
        elif action in ("balance", "token"):
            argv.append(args.get("user") or "rox_demo")
        return run(argv, int(args.get("timeout_s", 120)))

    if name == "sec_portscan":
        t = args["target"]
        ports = args.get("ports") or "1-65535"
        argv = ["rustscan", "-a", t, "-p", ports, "--no-banner",
                "--ulimit", "5000", "-b", str(args.get("batch", 4500))]
        return run(argv, int(args.get("timeout_s", 120)))

    if name == "sec_dirb":
        wl = args.get("wordlist") or "/usr/share/dirb/wordlists/common.txt"
        argv = ["feroxbuster", "--url", args["url"], "-w", wl, "-q", "--no-state",
                "--depth", str(args.get("depth", 1)), "--timeout", "10"]
        if args.get("extensions"):
            argv += ["-x", args["extensions"]]
        return run(argv, int(args.get("timeout_s", 180)))

    if name == "sec_fuzz":
        mode = args.get("mode") or "dir"
        wl = args.get("wordlist") or "/usr/share/dirb/wordlists/common.txt"
        argv = ["rustbuster", mode, "-w", wl, "--no-banner",
                "--no-progress-bar", "-t", str(args.get("threads", 10))]
        if args.get("url"):
            argv += ["-u", args["url"]]
        if args.get("domain"):
            argv += ["-d", args["domain"]]
        if args.get("method"):
            argv += ["-X", args["method"]]
        if args.get("extensions"):
            argv += ["-e", args["extensions"]]
        if args.get("body"):
            argv += ["-b", args["body"]]
        for h in args.get("headers") or []:
            argv += ["-H", h]
        if args.get("include_status"):
            argv += ["-s", args["include_status"]]
        if args.get("ignore_status"):
            argv += ["-S", args["ignore_status"]]
        for s in args.get("include_string") or []:
            argv += ["-i", s]
        for s in args.get("ignore_string") or []:
            argv += ["-x", s]
        if mode in ("dir", "fuzz", "vhost", "dns") and not args.get("url") and not args.get("domain"):
            return False, f"{mode} mode needs url" + (" or domain" if mode in ("dns", "vhost") else "")
        return run(argv, int(args.get("timeout_s", 180)))

    if name == "sec_params":
        argv = ["x8", "-u", args["url"], "--timeout", "10"]
        if args.get("method"):
            argv += ["-m", args["method"]]
        return run(argv, int(args.get("timeout_s", 120)))

    if name == "sec_netcat":
        data = args.get("data") or ""
        data = data.replace("\\r", "\r").replace("\\n", "\n").encode()
        argv = ["rcat", args["host"], str(args["port"])]
        ok, out = run(argv, int(args.get("timeout_s", 10)), stdin_data=data or b"\n")
        return ok, out

    return False, f"unknown tool {name}"


def main():
    out = sys.stdout

    def send(obj):
        out.write(json.dumps(obj) + "\n")
        out.flush()

    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        mid = msg.get("id")
        method = msg.get("method")
        params = msg.get("params") or {}

        if method == "initialize":
            send({"jsonrpc": "2.0", "id": mid, "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": {"tools": {"listChanged": False}},
                "serverInfo": {"name": "sec-mcp", "version": "1.0.0"}}})
        elif method in ("notifications/initialized", "initialized"):
            pass
        elif method == "ping":
            send({"jsonrpc": "2.0", "id": mid, "result": {}})
        elif method == "tools/list":
            send({"jsonrpc": "2.0", "id": mid, "result": {"tools": TOOLS}})
        elif method == "tools/call":
            ok, text = call(params.get("name", ""), params.get("arguments") or {})
            send({"jsonrpc": "2.0", "id": mid, "result": {
                "content": [{"type": "text", "text": text}], "isError": not ok}})
        elif mid is not None:
            send({"jsonrpc": "2.0", "id": mid,
                  "error": {"code": -32601, "message": f"method not found: {method}"}})


if __name__ == "__main__":
    main()
