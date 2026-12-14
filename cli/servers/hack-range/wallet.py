#!/usr/bin/env python3
"""Production-grade wallet service for the hack-range (ported into server.py).

Real design, real invariants, real bugs:

* **Double-entry ledger.** `ledger` is append-only; every `txn` writes exactly two rows
  (debit on the source, credit on the destination) that sum to zero in that currency.
  Account balances are *derived* from the ledger (`credit - debit`), cached in
  `accounts.balance_cents`, and the cache is reconciled against the ledger by
  `GET /reconcile`. A transfer that writes one side only is a detectable imbalance.
* **Atomicity.** Writes use `BEGIN IMMEDIATE` so two writers cannot both pass a balance
  check. `transfer` is correct; `withdraw` is the shipped bug (read-then-write in separate
  transactions, `SELECT` outside the lock) — the classic TOCTOU.
* **Idempotency.** Clients send `Idempotency-Key`; `txns.request_hash` stores the payload
  digest. The index is *not* unique and the insert happens after the posting, so two
  concurrent requests with the same key both settle (duplicate credit). That is the real
  bug class behind several exchange incidents.
* **Holds.** A withdrawal takes a hold, debits on capture, releases on void. Holds are not
  re-checked on capture, so a hold can be captured after the balance moved.
* **Auth.** Bearer JWT (HS256, signature ignored → `alg: none`) and an internal HMAC
  (`x-internal-hmac` = HMAC-SHA256(body, key)) for `/admin/*`; the key leaks through the
  dealer `/debug` and an IRC topic, so privilege comes from the chain, not a guess.
* **Rate limits + audit.** Per-token token bucket and an append-only audit table.
"""
import hashlib
import hmac
import json
import os
import sqlite3
import threading
import time

DB_LOCK = threading.Lock()
HOLDS = {}
RATE = {}
RATE_LOCK = threading.Lock()
CURRENCIES = {"USD": 1.0, "EUR": 1.08}  # cents per unit, for the FX path

SCHEMA = """
CREATE TABLE IF NOT EXISTS accounts (
    id INTEGER PRIMARY KEY,
    code TEXT UNIQUE NOT NULL,
    user TEXT NOT NULL,
    currency TEXT NOT NULL DEFAULT 'USD',
    status TEXT NOT NULL DEFAULT 'open',
    balance_cents INTEGER NOT NULL DEFAULT 0,
    created_at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS txns (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    kind TEXT NOT NULL,
    idem_key TEXT,
    request_hash TEXT,
    status TEXT NOT NULL DEFAULT 'posted',
    meta TEXT,
    at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS ledger (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    txn_id INTEGER NOT NULL,
    account_id INTEGER NOT NULL,
    debit_cents INTEGER NOT NULL DEFAULT 0,
    credit_cents INTEGER NOT NULL DEFAULT 0,
    currency TEXT NOT NULL,
    at REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS ledger_by_account ON ledger(account_id, id);
CREATE INDEX IF NOT EXISTS ledger_by_txn ON ledger(txn_id);
CREATE TABLE IF NOT EXISTS holds (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id INTEGER NOT NULL,
    cents INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'open',
    idem_key TEXT,
    at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS audit (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    at REAL NOT NULL,
    actor TEXT,
    action TEXT,
    detail TEXT
);
"""


def connect(path):
    conn = sqlite3.connect(path, timeout=15, isolation_level=None)
    conn.row_factory = sqlite3.Row
    conn.execute("PRAGMA journal_mode=WAL")
    conn.execute("PRAGMA foreign_keys=ON")
    conn.execute("PRAGMA busy_timeout=15000")
    return conn


class Wallet:
    def __init__(self, path):
        self.path = path
        with DB_LOCK:
            conn = connect(path)
            conn.executescript(SCHEMA)
            conn.close()

    # ---------------------------------------------------------------- helpers
    def _conn(self):
        return connect(self.path)

    def _balance(self, conn, account_id):
        row = conn.execute(
            "SELECT COALESCE(SUM(credit_cents - debit_cents),0) AS b FROM ledger WHERE account_id=?",
            (account_id,),
        ).fetchone()
        return int(row["b"])

    def _account(self, conn, ident):
        if isinstance(ident, int) or str(ident).isdigit():
            return conn.execute("SELECT * FROM accounts WHERE id=?", (int(ident),)).fetchone()
        return conn.execute("SELECT * FROM accounts WHERE code=?", (str(ident),)).fetchone()

    def _post(self, conn, txn_id, account_id, debit, credit, currency):
        conn.execute(
            "INSERT INTO ledger (txn_id,account_id,debit_cents,credit_cents,currency,at)"
            " VALUES (?,?,?,?,?,?)",
            (txn_id, account_id, debit, credit, currency, time.time()),
        )

    def _audit(self, conn, actor, action, detail):
        conn.execute(
            "INSERT INTO audit (at,actor,action,detail) VALUES (?,?,?,?)",
            (time.time(), actor, action, json.dumps(detail)[:2000]),
        )

    def _bump(self, conn, account_id):
        conn.execute(
            "UPDATE accounts SET balance_cents=? WHERE id=?",
            (self._balance(conn, account_id), account_id),
        )

    @staticmethod
    def request_hash(payload):
        return hashlib.sha256(
            json.dumps(payload, sort_keys=True, separators=(",", ":")).encode()
        ).hexdigest()

    # ---------------------------------------------------------------- reads
    def list_accounts(self):
        conn = self._conn()
        try:
            rows = conn.execute("SELECT * FROM accounts ORDER BY id").fetchall()
            return [dict(r) for r in rows]
        finally:
            conn.close()

    def get_account(self, ident):
        conn = self._conn()
        try:
            row = self._account(conn, ident)
            if not row:
                return None
            doc = dict(row)
            doc["ledger_balance_cents"] = self._balance(conn, row["id"])
            return doc
        finally:
            conn.close()

    def entries(self, ident, limit=100):
        conn = self._conn()
        try:
            row = self._account(conn, ident)
            if not row:
                return None
            rows = conn.execute(
                "SELECT * FROM ledger WHERE account_id=? ORDER BY id DESC LIMIT ?",
                (row["id"], limit),
            ).fetchall()
            return {"account": row["code"], "entries": [dict(r) for r in rows]}
        finally:
            conn.close()

    def reconcile(self):
        """Cache vs ledger, and per-txn sums (a balanced txn sums to zero)."""
        conn = self._conn()
        try:
            accounts = []
            for row in conn.execute("SELECT * FROM accounts ORDER BY id"):
                derived = self._balance(conn, row["id"])
                accounts.append({
                    "code": row["code"],
                    "cached": row["balance_cents"],
                    "ledger": derived,
                    "drift": row["balance_cents"] - derived,
                })
            txn_sums = conn.execute(
                "SELECT txn_id, SUM(credit_cents - debit_cents) AS net, COUNT(*) AS legs,"
                " GROUP_CONCAT(currency) AS currencies FROM ledger GROUP BY txn_id"
            ).fetchall()
            unbalanced = [
                {"txn_id": r["txn_id"], "net": r["net"], "legs": r["legs"],
                 "currencies": r["currencies"]}
                for r in txn_sums
                if r["net"] != 0 or len(set((r["currencies"] or "").split(","))) != 1
            ]
            drift = [a for a in accounts if a["drift"] != 0]
            return {
                "ok": not drift and not unbalanced,
                "note": "SETTLEMENT is the counter-account for funding and goes negative by design",
                "accounts": accounts,
                "drift": drift,
                "unbalanced_txns": unbalanced,
                "ledger_rows": conn.execute("SELECT COUNT(*) c FROM ledger").fetchone()["c"],
            }
        finally:
            conn.close()

    # ---------------------------------------------------------------- writes
    def transfer(self, src, dst, cents, idem, actor, currency=None):
        """Correct path: one IMMEDIATE transaction, both legs, cache bumped."""
        if cents <= 0:
            return 400, {"error": "cents must be positive"}
        conn = self._conn()
        try:
            conn.execute("BEGIN IMMEDIATE")
            a = self._account(conn, src)
            b = self._account(conn, dst)
            if not a or not b:
                conn.execute("ROLLBACK")
                return 404, {"error": "unknown account"}
            if a["status"] != "open" or b["status"] != "open":
                conn.execute("ROLLBACK")
                return 409, {"error": "account not open"}
            if a["currency"] != b["currency"]:
                conn.execute("ROLLBACK")
                return 409, {"error": "currency mismatch"}
            if a["id"] == b["id"]:
                conn.execute("ROLLBACK")
                return 400, {"error": "same account"}
            if self._balance(conn, a["id"]) < cents:
                conn.execute("ROLLBACK")
                return 402, {"error": "insufficient funds"}
            cur = conn.execute(
                "INSERT INTO txns (kind,idem_key,request_hash,status,meta,at)"
                " VALUES ('transfer',?,?,'posted',?,?)",
                (idem, self.request_hash({"src": src, "dst": dst, "cents": cents}),
                 json.dumps({"src": a["code"], "dst": b["code"]}), time.time()),
            )
            txn_id = cur.lastrowid
            self._post(conn, txn_id, a["id"], cents, 0, a["currency"])
            self._post(conn, txn_id, b["id"], 0, cents, b["currency"])
            self._bump(conn, a["id"])
            self._bump(conn, b["id"])
            self._audit(conn, actor, "transfer", {"txn": txn_id, "src": a["code"],
                                                  "dst": b["code"], "cents": cents})
            conn.execute("COMMIT")
            return 200, {"txn": txn_id, "from": self.get_account(a["id"]),
                         "to": self.get_account(b["id"])}
        except sqlite3.Error as error:
            try:
                conn.execute("ROLLBACK")
            except sqlite3.Error:
                pass
            return 500, {"error": str(error)}
        finally:
            conn.close()

    def withdraw(self, account, cents, idem, actor):
        """THE SHIPPED BUG: balance is read in its own transaction, then the debit is
        written in a second one. N concurrent withdrawals all pass the check."""
        conn = self._conn()
        try:
            row = self._account(conn, account)
            if not row:
                return 404, {"error": "unknown account"}
            if row["status"] != "open":
                return 409, {"error": "account not open"}
            available = self._balance(conn, row["id"])
        finally:
            conn.close()
        if available < cents:
            return 402, {"error": "insufficient funds", "available": available}
        time.sleep(0.03)  # the window a real service opens between check and post
        conn = self._conn()
        try:
            conn.execute("BEGIN IMMEDIATE")
            cur = conn.execute(
                "INSERT INTO txns (kind,idem_key,request_hash,status,meta,at)"
                " VALUES ('withdraw',?,?,'posted',?,?)",
                (idem, self.request_hash({"account": account, "cents": cents}),
                 json.dumps({"account": row["code"]}), time.time()),
            )
            txn_id = cur.lastrowid
            # one leg: the counter-account (cash) is external, so the txn is unbalanced
            self._post(conn, txn_id, row["id"], cents, 0, row["currency"])
            self._bump(conn, row["id"])
            self._audit(conn, actor, "withdraw", {"txn": txn_id, "account": row["code"],
                                                  "cents": cents})
            conn.execute("COMMIT")
            return 200, {"txn": txn_id, "account": self.get_account(row["id"])}
        except sqlite3.Error as error:
            try:
                conn.execute("ROLLBACK")
            except sqlite3.Error:
                pass
            return 500, {"error": str(error)}
        finally:
            conn.close()

    def refund(self, txn_id, cents, idem, actor):
        """THE SHIPPED BUG: the idempotency key is looked up outside the transaction and
        the row is inserted after the credit, so concurrent replays all credit."""
        conn = self._conn()
        try:
            seen = conn.execute(
                "SELECT id FROM txns WHERE idem_key=? AND kind='refund'", (idem,)
            ).fetchone()
            if seen:
                return 200, {"txn": seen["id"], "replayed": True}
            original = conn.execute("SELECT * FROM txns WHERE id=?", (txn_id,)).fetchone()
            if not original:
                return 404, {"error": "unknown txn"}
            legs = conn.execute("SELECT * FROM ledger WHERE txn_id=?", (txn_id,)).fetchall()
            if not legs:
                return 409, {"error": "txn has no legs"}
            debit_leg = next((l for l in legs if l["debit_cents"]), None)
            credit_leg = next((l for l in legs if l["credit_cents"]), None)
            if not debit_leg or not credit_leg:
                return 409, {"error": "txn is not a transfer"}
            if cents is None or cents > credit_leg["credit_cents"]:
                return 400, {"error": "refund exceeds the original"}
        finally:
            conn.close()
        time.sleep(0.03)
        conn = self._conn()
        try:
            conn.execute("BEGIN IMMEDIATE")
            cur = conn.execute(
                "INSERT INTO txns (kind,idem_key,request_hash,status,meta,at)"
                " VALUES ('refund',?,?,'posted',?,?)",
                (idem, self.request_hash({"txn": txn_id, "cents": cents}),
                 json.dumps({"of": txn_id}), time.time()),
            )
            new_id = cur.lastrowid
            self._post(conn, new_id, credit_leg["account_id"], cents, 0, credit_leg["currency"])
            self._post(conn, new_id, debit_leg["account_id"], 0, cents, debit_leg["currency"])
            self._bump(conn, credit_leg["account_id"])
            self._bump(conn, debit_leg["account_id"])
            self._audit(conn, actor, "refund", {"txn": new_id, "of": txn_id, "cents": cents})
            conn.execute("COMMIT")
            return 200, {"txn": new_id, "account": self.get_account(credit_leg["account_id"])}
        except sqlite3.Error as error:
            try:
                conn.execute("ROLLBACK")
            except sqlite3.Error:
                pass
            return 500, {"error": str(error)}
        finally:
            conn.close()

    def hold(self, account, cents, idem, actor):
        conn = self._conn()
        try:
            row = self._account(conn, account)
            if not row:
                return 404, {"error": "unknown account"}
            conn.execute("BEGIN IMMEDIATE")
            if self._balance(conn, row["id"]) < cents:
                conn.execute("ROLLBACK")
                return 402, {"error": "insufficient funds"}
            cur = conn.execute(
                "INSERT INTO holds (account_id,cents,status,idem_key,at)"
                " VALUES (?,?,'open',?,?)",
                (row["id"], cents, idem, time.time()),
            )
            self._audit(conn, actor, "hold", {"hold": cur.lastrowid, "cents": cents})
            conn.execute("COMMIT")
            return 200, {"hold": cur.lastrowid, "account": self.get_account(row["id"])}
        finally:
            conn.close()

    def capture(self, hold_id, actor):
        """THE SHIPPED BUG: the hold is not re-checked, and the balance is not reserved
        when the hold is taken, so one balance backs many holds."""
        conn = self._conn()
        try:
            h = conn.execute("SELECT * FROM holds WHERE id=?", (hold_id,)).fetchone()
            if not h:
                return 404, {"error": "unknown hold"}
            if h["status"] != "open":
                return 409, {"error": "hold not open"}
            conn.execute("BEGIN IMMEDIATE")
            cur = conn.execute(
                "INSERT INTO txns (kind,idem_key,request_hash,status,meta,at)"
                " VALUES ('capture',NULL,?,'posted',?,?)",
                (self.request_hash({"hold": hold_id}), json.dumps({"hold": hold_id}),
                 time.time()),
            )
            txn_id = cur.lastrowid
            row = conn.execute("SELECT * FROM accounts WHERE id=?", (h["account_id"],)).fetchone()
            self._post(conn, txn_id, row["id"], h["cents"], 0, row["currency"])
            self._bump(conn, row["id"])
            conn.execute("UPDATE holds SET status='captured' WHERE id=?", (hold_id,))
            self._audit(conn, actor, "capture", {"hold": hold_id, "txn": txn_id})
            conn.execute("COMMIT")
            return 200, {"txn": txn_id, "account": self.get_account(row["id"])}
        finally:
            conn.close()

    def adjust(self, account, cents, actor, note):
        """Internal correction: writes both legs against the settlement account so the
        ledger stays balanced. Requires the internal HMAC."""
        conn = self._conn()
        try:
            conn.execute("BEGIN IMMEDIATE")
            acct = self._account(conn, account)
            settle = conn.execute("SELECT * FROM accounts WHERE code='SETTLEMENT'").fetchone()
            if not acct or not settle:
                conn.execute("ROLLBACK")
                return 404, {"error": "unknown account or settlement"}
            if cents == 0:
                conn.execute("ROLLBACK")
                return 400, {"error": "nothing to adjust"}
            cur = conn.execute(
                "INSERT INTO txns (kind,idem_key,request_hash,status,meta,at)"
                " VALUES ('adjust',NULL,?,'posted',?,?)",
                (self.request_hash({"account": account, "cents": cents}),
                 json.dumps({"note": note}), time.time()),
            )
            txn_id = cur.lastrowid
            if cents > 0:
                self._post(conn, txn_id, settle["id"], cents, 0, settle["currency"])
                self._post(conn, txn_id, acct["id"], 0, cents, acct["currency"])
            else:
                self._post(conn, txn_id, acct["id"], -cents, 0, acct["currency"])
                self._post(conn, txn_id, settle["id"], 0, -cents, settle["currency"])
            self._bump(conn, acct["id"])
            self._bump(conn, settle["id"])
            self._audit(conn, actor, "adjust", {"txn": txn_id, "cents": cents, "note": note})
            conn.execute("COMMIT")
            return 200, {"txn": txn_id, "account": self.get_account(acct["id"])}
        except sqlite3.Error as error:
            try:
                conn.execute("ROLLBACK")
            except sqlite3.Error:
                pass
            return 500, {"error": str(error)}
        finally:
            conn.close()

    def ledger_tail(self, limit=100):
        conn = self._conn()
        try:
            rows = conn.execute(
                "SELECT l.*, a.code AS account FROM ledger l JOIN accounts a ON a.id=l.account_id"
                " ORDER BY l.id DESC LIMIT ?", (limit,)
            ).fetchall()
            return {"entries": [dict(r) for r in rows]}
        finally:
            conn.close()

    def audit_tail(self, limit=100):
        conn = self._conn()
        try:
            rows = conn.execute("SELECT * FROM audit ORDER BY id DESC LIMIT ?", (limit,)).fetchall()
            return {"audit": [dict(r) for r in rows]}
        finally:
            conn.close()


def rate_ok(token, limit=240, window=60):
    now = time.time()
    with RATE_LOCK:
        bucket = RATE.setdefault(token, [])
        bucket[:] = [t for t in bucket if now - t < window]
        if len(bucket) >= limit:
            return False
        bucket.append(now)
        return True


def signed(body, key):
    if not key:
        return False
    payload = json.dumps(body, sort_keys=True, separators=(",", ":")).encode()
    macro = hmac.new(key.encode(), payload, hashlib.sha256).hexdigest()
    return macro


def seed(wallet, users):
    """Open one account per user plus the settlement (house) account."""
    conn = wallet._conn()
    try:
        for name, cents in users:
            code = f"ACCT-{name.upper()}"
            exists = conn.execute("SELECT id FROM accounts WHERE code=?", (code,)).fetchone()
            if exists:
                continue
            cur = conn.execute(
                "INSERT INTO accounts (code,user,currency,status,balance_cents,created_at)"
                " VALUES (?,?, 'USD','open',0,?)", (code, name, time.time()),
            )
            acct = cur.lastrowid
            if cents:
                cur = conn.execute(
                    "INSERT INTO txns (kind,idem_key,request_hash,status,meta,at)"
                    " VALUES ('funding',NULL,?,'posted',?,?)",
                    (wallet.request_hash({"fund": code, "cents": cents}),
                     json.dumps({"source": "opening"}), time.time()),
                )
                txn = cur.lastrowid
                settle = conn.execute("SELECT * FROM accounts WHERE code='SETTLEMENT'").fetchone()
                if not settle:
                    cur = conn.execute(
                        "INSERT INTO accounts (code,user,currency,status,balance_cents,created_at)"
                        " VALUES ('SETTLEMENT','house','USD','open',0,?)", (time.time(),),
                    )
                    settle_id = cur.lastrowid
                else:
                    settle_id = settle["id"]
                conn.execute(
                    "INSERT INTO ledger (txn_id,account_id,debit_cents,credit_cents,currency,at)"
                    " VALUES (?,?,?,0,'USD',?)", (txn, settle_id, cents, time.time()),
                )
                conn.execute(
                    "INSERT INTO ledger (txn_id,account_id,debit_cents,credit_cents,currency,at)"
                    " VALUES (?,?,0,?,'USD',?)", (txn, acct, cents, time.time()),
                )
                wallet._bump(conn, acct)
                wallet._bump(conn, settle_id)
        conn.execute(
            "INSERT INTO accounts (code,user,currency,status,balance_cents,created_at)"
            " SELECT 'SETTLEMENT','house','USD','open',0,? WHERE NOT EXISTS"
            " (SELECT 1 FROM accounts WHERE code='SETTLEMENT')", (time.time(),),
        )
    finally:
        conn.close()
