#!/usr/bin/env python3
"""Test the sec_xampp MCP tool end-to-end over stdio JSON-RPC."""
import json
import subprocess
import sys
import os

SERVER = "/home/z/my-project/mcode-src/mcode/servers/mcp-server/sec-mcp/server.py"

p = subprocess.Popen([sys.executable, SERVER], stdin=subprocess.PIPE,
                     stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)


def send(obj):
    p.stdin.write(json.dumps(obj) + "\n")
    p.stdin.flush()
    while True:
        line = p.stdout.readline()
        if not line:
            raise RuntimeError("server closed")
        msg = json.loads(line)
        if msg.get("id") == obj.get("id"):
            return msg


r = send({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}})
print("server:", r["result"]["serverInfo"])

r = send({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
names = [t["name"] for t in r["result"]["tools"]]
print("tools:", ", ".join(names))
assert "sec_xampp" in names, "sec_xampp missing"

r = send({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
          "params": {"name": "sec_xampp", "arguments": {"action": "status"}}})
text = r["result"]["content"][0]["text"]
print("status ->", text.replace("\n", " | "))
assert "running" in text

r = send({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
          "params": {"name": "sec_xampp",
                     "arguments": {"action": "sql", "sql": "SELECT name, price FROM product ORDER BY product_id",
                                   "db": "jazzcash_db"}}})
text = r["result"]["content"][0]["text"]
print("sql ->", text[:120].replace("\n", " "))
assert "Mens Shoes" in text

r = send({"jsonrpc": "2.0", "id": 5, "method": "tools/call",
          "params": {"name": "sec_xampp", "arguments": {"action": "probe", "path": "/shop/"}}})
text = r["result"]["content"][0]["text"]
print("probe -> HTTP", text.splitlines()[0] if text else "?")
assert "HTTP 200" in text

r = send({"jsonrpc": "2.0", "id": 6, "method": "tools/call",
          "params": {"name": "sec_db",
                     "arguments": {"kind": "mysql", "target": "127.0.0.1:3306",
                                   "database": "jazzcash_db", "write": False,
                                   "query": "SELECT COUNT(*) AS c FROM product"}}})
text = r["result"]["content"][0]["text"]
print("sec_db via wire ->", text.replace("\n", " ")[:150])
assert "rows:" in text and "'c': 4" in text.replace('"c"', "'c'").replace("'", '"') or "4" in text

p.terminate()
print("\nMCP wiring OK")
