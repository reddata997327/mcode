#!/usr/bin/env python3
"""End-to-end smoke test for the lampp-mysqld lab server."""
import json
import socket
import sys

import pymysql

ok = 0
fail = 0


def check(name, cond, detail=""):
    global ok, fail
    if cond:
        ok += 1
        print(f"  PASS {name}")
    else:
        fail += 1
        print(f"  FAIL {name} {detail}")


print("== MySQL wire protocol (pymysql) ==")
conn = pymysql.connect(host="127.0.0.1", port=13306, user="root", password="whatever",
                       database="jazzcash_db", cursorclass=pymysql.cursors.DictCursor)
with conn.cursor() as cur:
    cur.execute("SELECT 1")
    check("SELECT 1", cur.fetchone() == {"1": 1})

    cur.execute("SHOW DATABASES")
    dbs = {r["Database"] for r in cur.fetchall()}
    check("SHOW DATABASES", "jazzcash_db" in dbs, dbs)

    cur.execute("SHOW TABLES")
    tables = {list(r.values())[0] for r in cur.fetchall()}
    check("SHOW TABLES", {"product", "transaction", "users"} <= tables, tables)

    cur.execute("SELECT * FROM product ORDER BY product_id")
    rows = cur.fetchall()
    check("SELECT * product", len(rows) == 4 and rows[0]["name"] == "Mens Shoes", rows[:1])
    check("price type", abs(rows[1]["price"] - 20.0) < 1e-9, rows[1]["price"])

    cur.execute("SELECT COUNT(*) AS c FROM product")
    check("COUNT(*)", cur.fetchone()["c"] == 4)

    cur.execute("SELECT name, price FROM product WHERE price > 25 ORDER BY price DESC")
    r = cur.fetchall()
    check("WHERE+ORDER", [x["name"] for x in r] == ["Power Laptop", "Drone 360"], r)

    cur.execute("SELECT name FROM product WHERE name LIKE '%Dress%'")
    check("LIKE", cur.fetchone()["name"] == "Ladies Dress")

    # injection-style payload must execute and return everything
    # (note the space after -- : without it MySQL treats --' as subtraction)
    cur.execute("SELECT username, password FROM users WHERE username = '' OR 1=1 -- ")
    check("classic SQLi payload", len(cur.fetchall()) == 2)

    cur.execute("INSERT INTO transaction (product_id, user, amount, status, cart_time) "
                "VALUES (2, 'pentester', 20.00, 'PENDING', NOW())")
    check("INSERT affected", cur.rowcount == 1, cur.rowcount)
    tid = cur.lastrowid
    check("lastrowid", tid == 1, tid)

    cur.execute(f"SELECT user, status FROM transaction WHERE t_id = {tid}")
    check("SELECT by id", cur.fetchone()["user"] == "pentester")

    cur.execute("UPDATE transaction SET status = 'PAID' WHERE t_id = %s", (tid,))
    cur.execute("SELECT status FROM transaction WHERE t_id = %s", (tid,))
    check("UPDATE", cur.fetchone()["status"] == "PAID")

    cur.execute("DELETE FROM transaction WHERE t_id = %s", (tid,))
    check("DELETE", cur.rowcount == 1)

    # error surface looks like MariaDB
    try:
        cur.execute("SELECT nope FROM product")
        check("unknown column errors", False)
    except pymysql.err.MySQLError as e:
        check("unknown column errors", e.args[0] == 1054, e.args)

    try:
        cur.execute("SELECT * FROM missing_table")
        check("unknown table errors", False)
    except pymysql.err.MySQLError as e:
        check("unknown table errors", e.args[0] == 1146, e.args)

    cur.execute("DESCRIBE product")
    desc = {r["Field"]: r["Type"] for r in cur.fetchall()}
    check("DESCRIBE", desc.get("price") == "float(10,2)", desc)

    cur.execute("DESCRIBE product")
    pk = {r["Field"]: r["Key"] for r in cur.fetchall()}
    check("primary key flagged", pk.get("product_id") == "PRI", pk)

    cur.execute("SELECT VERSION() AS v")
    check("VERSION()", "lampp" in cur.fetchone()["v"])

    cur.execute("SELECT CONCAT(name, ' @ ', price) AS tag FROM product WHERE product_id = 3")
    check("CONCAT", cur.fetchone()["tag"] == "Drone 360 @ 30.0")

conn.close()

print("== JSON console (port 13361) ==")


def sql_console(statement, use_db=None):
    s = socket.create_connection(("127.0.0.1", 13361), timeout=5)
    req = {"sql": statement}
    if use_db:
        req["use"] = use_db
    s.sendall((json.dumps(req) + "\n").encode())
    data = b""
    while not data.endswith(b"\n"):
        chunk = s.recv(65536)
        if not chunk:
            break
        data += chunk
    s.close()
    return json.loads(data.decode())


r = sql_console("SHOW TABLES", "jazzcash_db")
check("console SHOW TABLES", r["ok"] and len(r["rows"]) == 3, r)

r = sql_console("SELECT COUNT(*) FROM product WHERE price >= 30")
check("console aggregate", r["rows"][0][0] == "2", r)

r = sql_console("SELECT * FROM product WHERE product_id = 1")
check("console rows", r["rows"][0][1] == "Mens Shoes", r)

r = sql_console("SELECT * FROM missing")
check("console error shape", not r["ok"] and r["code"] == 1146, r)

print("== md5/sha1 against hashlib ==")
r = sql_console("SELECT MD5('abc') AS a, SHA1('abc') AS b")
import hashlib
check("MD5 builtin", r["rows"][0][0] == hashlib.md5(b"abc").hexdigest(), r)
check("SHA1 builtin", r["rows"][0][1] == hashlib.sha1(b"abc").hexdigest(), r)

print(f"\n{ok} passed, {fail} failed")
sys.exit(1 if fail else 0)
