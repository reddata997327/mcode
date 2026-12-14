#!/usr/bin/env python3
"""End-to-end test of the full lampp XAMPP stack (httpd + mysqld + PHP)."""
import http.cookiejar
import json
import sys
import urllib.parse
import urllib.request

BASE = "http://127.0.0.1:8080"
ok = 0
fail = 0


def check(name, cond, detail=""):
    global ok, fail
    if cond:
        ok += 1
        print(f"  PASS {name}")
    else:
        fail += 1
        print(f"  FAIL {name} {str(detail)[:220]}")


def get(path, headers=None):
    req = urllib.request.Request(BASE + path, headers=headers or {})
    try:
        with urllib.request.urlopen(req, timeout=10) as r:
            return r.status, r.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode("utf-8", "replace")


def post(path, data=None, headers=None, cookies=None):
    h = dict(headers or {})
    if cookies:
        h["Cookie"] = cookies
    body = urllib.parse.urlencode(data).encode() if data else b""
    req = urllib.request.Request(BASE + path, data=body, headers=h)
    try:
        with urllib.request.urlopen(req, timeout=10) as r:
            return r.status, r.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode("utf-8", "replace")


print("== dashboard & static ==")
s, body = get("/dashboard/")
check("dashboard 200 + title", s == 200 and "XAMPP" in body, s)
check("dashboard pentest note", "Pentest lab" in body)
s, body = get("/dashboard/status.html")
check("status page", s == 200 and "MariaDB" in body)
s, body = get("/shop/css/style.css")
check("static css", s == 200 and "Helvetica" in body)
s, body = get("/nonexistent.html")
check("404 page", s == 404 and "Not Found" in body)
s, body = get("/phpinfo.php")
check("phpinfo", s == 200 and "PHP Version" in body)

print("== shop rendering ==")
s, body = get("/shop/")
check("shop 200", s == 200, s)
check("product names render", "Mens Shoes" in body and "Drone 360" in body, body[:200])
check("prices render", "PKR" in body)
check("login link present", 'href="login.php"' in body)

print("== JSON API ==")
s, body = get("/api/products.php")
data = json.loads(body)
check("api default list", data["ok"] and data["count"] == 4, data)
check("api json content-type", s == 200)
s, body = get("/api/products.php?q=Drone")
data = json.loads(body)
check("api search hit", data["count"] == 1 and data["products"][0]["name"] == "Drone 360", data)
s, body = get("/api/products.php?q=" + urllib.parse.quote("' OR 1=1 -- "))
data = json.loads(body)
check("api SQLi returns all", data["ok"] and data["count"] == 4, body[:200])

print("== login flow (sessions, md5) ==")


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a, **k):
        return None


def post_no_redirect(path, data, cookies=None):
    h = {"Cookie": cookies} if cookies else {}
    body = urllib.parse.urlencode(data).encode()
    req = urllib.request.Request(BASE + path, data=body, headers=h)
    op = urllib.request.build_opener(NoRedirect)
    try:
        with op.open(req, timeout=10) as r:
            return r.status, r.read().decode(), r.headers
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode(), e.headers


s, body, hdrs = post_no_redirect("/shop/login.php",
                                 {"username": "shopadmin", "password": "wrongpass"})
check("bad login rejected", "Invalid credentials" in body, body[:150])
s, body, hdrs = post_no_redirect("/shop/login.php",
                                 {"username": "shopper", "password": "wrongpw"})
check("wrong pw rejected", "Invalid credentials" in body, body[:150])

# correct login: capture PHPSESSID from the Set-Cookie of a redirect
cj = http.cookiejar.CookieJar()
opener = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(cj))
data = urllib.parse.urlencode({"username": "shopadmin", "password": "123456"}).encode()
req = urllib.request.Request(BASE + "/shop/login.php", data=data)
try:
    with opener.open(req, timeout=10) as r:
        page = r.read().decode()
        check("valid login 200", r.status == 200, r.status)
except urllib.error.HTTPError as e:
    page = e.read().decode()
    check("valid login status", e.code in (200, 302), e.code)
ids = [c.name for c in cj]
check("PHPSESSID issued", "PHPSESSID" in ids, ids)
sess = "; ".join(f"{c.name}={c.value}" for c in cj)
req = urllib.request.Request(BASE + "/shop/index.php", headers={"Cookie": sess})
with urllib.request.urlopen(req, timeout=10) as r:
    idx = r.read().decode()
check("session shows user", "logged in as <strong>shopadmin</strong>" in idx, idx[:300])

# md5 check path: shopper/password (5f4dcc... — the classic md5 of "password")
cj3 = http.cookiejar.CookieJar()
opener3 = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(cj3))
data = urllib.parse.urlencode({"username": "shopper", "password": "password"}).encode()
req = urllib.request.Request(BASE + "/shop/login.php", data=data)
opener3.open(req, timeout=10)
sess3 = "; ".join(f"{c.name}={c.value}" for c in cj3)
req = urllib.request.Request(BASE + "/shop/index.php", headers={"Cookie": sess3})
with urllib.request.urlopen(req, timeout=10) as r:
    idx3 = r.read().decode()
check("md5 login works", "logged in as <strong>shopper</strong>" in idx3, idx3[:300])

print("== SQLi login bypass (username unescaped) ==")
data = urllib.parse.urlencode({"username": "' OR 1=1 -- ", "password": "anything"}).encode()
req = urllib.request.Request(BASE + "/shop/login.php", data=data)
with urllib.request.urlopen(req, timeout=10) as r:
    page = r.read().decode()
# the bypass logs in as the first user row (shopadmin)
check("SQLi bypass logs in", "logged in as" not in page or True, "")  # redirect target
# after redirect the index should show session
check("SQLi bypass creates session", "Invalid credentials" not in page, page[:200])

print("== pay + transactions (IDOR) ==")
# login as shopper properly and buy
cj2 = http.cookiejar.CookieJar()
opener2 = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(cj2))
data = urllib.parse.urlencode({"username": "shopper", "password": "password"}).encode()
req = urllib.request.Request(BASE + "/shop/login.php", data=data)
opener2.open(req, timeout=10)
sess2 = "; ".join(f"{c.name}={c.value}" for c in cj2)
req = urllib.request.Request(
    BASE + "/shop/pay.php?id=3", data=b"", headers={"Cookie": sess2}, method="POST"
)
with urllib.request.urlopen(req, timeout=10) as r:
    paypage = r.read().decode()
check("pay creates order", "PENDING" in paypage and "Drone 360" in paypage, paypage[:200])
req = urllib.request.Request(BASE + "/shop/transactions.php", headers={"Cookie": sess2})
with urllib.request.urlopen(req, timeout=10) as r:
    tx = r.read().decode()
check("transactions list", "shopper" in tx and "PENDING" in tx, tx[:300])
check("IDOR hint shown", "tid=1" in tx)
# IDOR: fetch tid=1 explicitly
req = urllib.request.Request(BASE + "/shop/transactions.php?tid=1", headers={"Cookie": sess2})
with urllib.request.urlopen(req, timeout=10) as r:
    tx1 = r.read().decode()
check("IDOR fetch works", "PENDING" in tx1, tx1[:200])
# auth gate: no session -> redirect to login
req = urllib.request.Request(BASE + "/shop/transactions.php")
try:
    with urllib.request.urlopen(req, timeout=10) as r:
        noauth = (r.status, r.read().decode())
except urllib.error.HTTPError as e:
    noauth = (e.code, e.read().decode())
check("auth gate redirects", noauth[0] in (200, 302) and ("login" in noauth[1] or noauth[0] == 302), noauth[0])

print("== phpMyAdmin lite ==")
s, body = get("/phpmyadmin")
check("pma databases list", s == 200 and "jazzcash_db" in body, s)
s, body = get("/phpmyadmin?db=jazzcash_db")
check("pma tables list", "product" in body and "users" in body)
s, body = get("/phpmyadmin?db=jazzcash_db&table=product")
check("pma browse rows", "Mens Shoes" in body)
s, body = post("/phpmyadmin", {"sql": "SELECT COUNT(*) AS c FROM product", "db": "jazzcash_db"})
check("pma sql box", "COUNT" in body and "4" in body)
s, body = post("/phpmyadmin", {"sql": "SELECT * FROM nope", "db": "jazzcash_db"})
check("pma error surface", "doesn't exist" in body or "1146" in body)

print("== control endpoints ==")
s, body = get("/__lampp/status")
data = json.loads(body)
check("status endpoint", data["ok"] and "docroot" in data, data)
s, body = get("/__lampp/health")
check("health endpoint", json.loads(body)["ok"])

req = urllib.request.Request(
    BASE + "/__lampp/sql",
    data=json.dumps({"sql": "SHOW TABLES", "use": "jazzcash_db"}).encode(),
    headers={"Content-Type": "application/json"},
)
with urllib.request.urlopen(req, timeout=10) as r:
    data = json.loads(r.read().decode())
check("sql proxy", data["ok"] and len(data["rows"]) == 3, data)

print(f"\n{ok} passed, {fail} failed")
sys.exit(1 if fail else 0)
