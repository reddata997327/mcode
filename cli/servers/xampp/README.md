# xampp — the runnable XAMPP lab stack

A pure-Rust, zero-dependency XAMPP replica that **runs** (unlike
`crates/xampp`, which is the *build system* that produces XAMPP installers —
that crate stays where it is). Same folder conventions as the other
`servers/` entries (`azfront`, `objstore`): one folder per daemon, one
`main.rs`, no external crates, builds with plain `cargo build`.

```
mysql/     lampp-mysqld — MariaDB stand-in
             127.0.0.1:3306   real MySQL wire protocol (handshake v10,
                              mysql_native_password, COM_QUERY text
                              resultsets) → pymysql / mysql CLI / sec_db
                              connect unchanged; accepts ANY credentials
             127.0.0.1:33061  JSON-line SQL console for internal callers
             storage          one JSON file per table under the datadir
apache/    lampp-httpd — Apache stand-in
             static htdocs, mime types, index resolution, dir listings
             PHP subset interpreter (php.rs): template blocks, <?= ?>,
             $_GET/$_POST/$_REQUEST/$_SERVER/$_COOKIE/$_SESSION, sessions,
             header()/setcookie(), md5/sha1/sha256, json_encode/decode,
             include/require, and a mysqli_* family that talks to the
             mysqld console — the shop app really queries the DB
             /phpmyadmin      phpMyAdmin-lite: browse + SQL runner
             /__lampp/sql     POST {"sql":..,"use":..} → JSON result
             /__lampp/status  health + docroot + console state
htdocs/    the document root
             dashboard/       XAMPP welcome page + status page
             phpinfo.php      phpinfo() stand-in
             shop/            jazzcash-rest-api demo — the pentest target:
                              login (SQLi in username, md5 passwords,
                              sessions), pay (no auth), transactions.php
                              (IDOR on t_id), api/products.php (LIKE
                              injection with surfaced SQL errors)
             api/             JSON endpoints
seed/      lampp_seed.sql — CREATE DATABASE jazzcash_db + the phpMyAdmin
           dump of the payments app (product table verbatim) + lab extras
           (transaction, users with md5 password rows)
lampp      the ctlscript.sh port: start/stop/restart/status/reset/sql/probe
etc/lampp.conf  ports + paths (XAMPP_<KEY> env overrides work)
```

## Run

```sh
cargo build --release --manifest-path mysql/Cargo.toml
cargo build --release --manifest-path apache/Cargo.toml
./lampp start
./lampp status
./lampp sql "SHOW TABLES" --db jazzcash_db
./lampp probe /shop/
./lampp stop
```

State lives under `$HOME` (nothing outside): tables in
`~/.local/share/mcode/xampp/var/mysql/<db>/<table>.json`, pid files and
the access log in `~/.local/state/mcode/xampp/`. `./lampp reset` wipes
the datadir; the seed re-imports on the next start.

## Link to the backend

* **sec-mcp** (`servers/mcp-server/sec-mcp/server.py`) gains `sec_xampp`
  (start/stop/status/restart/reset/sql/probe) — the agent drives the whole
  stack over MCP; `sec_db kind=mysql target=127.0.0.1:3306` talks to the
  wire protocol directly; `sec_http` reaches Apache on 8080.
* **azfront** (`servers/web-server`) routes `lamp.pkr898.local` →
  `127.0.0.1:8080`, so the shop is reachable through the edge proxy like
  the rest of the range.
* **TUI** — `/xampp-*` slash commands already exist (crates/tui, the
  `crates/xampp` agent tools); they drive the build system, while
  `sec_xampp` drives this runnable stack.

## Attack-surface notes (on purpose, loopback only)

* mysqld accepts any user/password — the lab models an unhardened XAMPP.
* PHP shop keeps 2020 habits: string-built SQL, `md5()` passwords,
  `header("Location: ...")` without exit guards on every path, no CSRF
  tokens, no ownership checks on transaction ids.
* Everything binds 127.0.0.1; there is no TLS, no FTP, no mail.
