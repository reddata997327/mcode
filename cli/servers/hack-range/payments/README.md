# payments — the three JazzCash integrations

Three real JazzCash payment integrations are checked in here verbatim, plus the
attackable model of each that `server.py` serves on port **9115**.

| Dir | Origin | Stack | What it is |
|---|---|---|---|
| `node/` | `muzamil-pay-server` | Node 18+, zero deps | Hosted-checkout server: signed `pp_*` form, HMAC verify of JazzCash's return, orders, `/admin/setup` |
| `php/` | `jazzcash-rest-api` | PHP 7/8 + MySQL | REST v2.0 example: product cart, mobile/card charge to JazzCash, SQL-heavy, card form |
| `laravel/` | `akcybex/laravel-jazzcash` | Laravel package | `JazzCash::request()->setAmount(...)->toArray()`, response handler, `jazzcash_transactions` model |

None of these directories contain live credentials. The `node/` tree is the model
that `server.py`'s `9100`-range tier re-implements (same hash algorithm, same
endpoints, same products) with the bugs listed in `../SKILL.md`.

## Run the attackable model

The `jazzcash` tier is part of the range; start it with the rest:

```sh
python3 ../server.py --reset --data /tmp/opencode/rd
curl -s http://127.0.0.1:9115/          # gateways: node, php, laravel
```

## Real install — node/

```sh
cd node
node server.js                 # PORT=3000 by default
node test-self.js              # 30 checks, no network
```

Credentials, via env (preferred) or the one-time setup page:

```sh
export JAZZCASH_MERCHANT_ID=MCxxxxx
export JAZZCASH_PASSWORD=...
export JAZZCASH_INTEGRITY_SALT=...
export JAZZCASH_ENV=sandbox        # or production
export BASE_URL=http://localhost:3000
# SETUP_TOKEN=optional-fixed-token-for-admin-setup
```

Startup prints a random `SETUP TOKEN` to the console; open
`/admin/setup?token=<token>`, save Merchant ID / Password / Integrity Salt, then
register `https://<host>/pay/return` in the JazzCash merchant portal. That token is
console-only in the real server; the range exposes it at `GET /node/debug` (the bug).

## Real install — php/

1. Copy `php/` under the web root (or point a vhost at it).
2. `mysql -u root -p < database/jazzcash_db.sql` (creates `jazzcash_db.product`).
3. Edit `include/config.php`:
   ```php
   define('JAZZCASH_MERCHANT_ID', '...');
   define('JAZZCASH_PASSWORD', '...');
   define('JAZZCASH_INTEGERITY_SALT', '...');
   define('JAZZCASH_RETURN_URL', 'https://<host>/return.php');
   define('JAZZCASH_HTTP_POST_URL', 'https://sandbox.jazzcash.com.pk/ApplicationAPI/API/2.0/Purchase/DoMWalletTransaction');
   define('DB_HOST','...'); define('DB_USERNAME','...'); define('DB_PASSWORD','...'); define('DB_NAME','jazzcash_db');
   define('BASE_URL','http://localhost/jazzcash-rest-api');
   ```
4. Open `/index.php`, then `checkout.php?product_id=1`.

Real bugs preserved in the model: `checkout.php` interpolates `$_GET['product_id']`
straight into SQL (`SELECT * FROM product WHERE product_id = $id`) and posts the
card number / CVV / CNIC to the server; `JazzcashApi::get_SecureHash` does not
filter to `pp_` fields. The model reproduces the SQLi and the card capture; the
source tree here is untouched.

## Real install — laravel/

It is a Composer package (`akcybex/laravel-jazzcash`), not a standalone app:

```sh
composer require akcybex/laravel-jazzcash
php artisan vendor:publish --provider="AKCybex\JazzCash\AKJazzCashServiceProvider"
php artisan migrate     # creates jazzcash_transactions
```

`.env`:

```dotenv
JAZZCASH_ENVIRONMENT=sandbox
SANDBOX_JAZZCASH_MERCHANT_ID=
SANDBOX_JAZZCASH_PASSWORD=
SANDBOX_JAZZCASH_INTEGERITY_SALT=
SANDBOX_JAZZCASH_RETURN_URL=https://<host>/jazzcash/payment
SANDBOX_JAZZCASH_ENDPOINT=https://sandbox.jazzcash.com.pk/CustomerPortal/transactionmanagement/merchantform
```

Checkout:

```php
$data = \AKCybex\JazzCash\Facades\JazzCash::request()
            ->setAmount($request->amount)   // <-- amount comes from the client
            ->toArray($order);
```

Response:

```php
Route::post('/jazzcash/payment', function (\Illuminate\Http\Request $request) {
    $jazzcash = \AKCybex\JazzCash\Facades\JazzCash::response();
    if ($jazzcash->code() == '000') { /* completed */ }
});
```

The package's `JazzCashRedirectRequest` puts `pp_HashKey` (the Integrity Salt) into
the data it returns for the checkout form, and `JazzCashRedirectResponse` marks the
transaction `completed` on `pp_ResponseCode == 000` without ever verifying
`pp_SecureHash`. The range models both: `GET /laravel/checkout` shows the salt in
`pp_HashKey`; `POST /laravel/callback` completes on the code alone.

## Notes

- These are payment-gateway integrations for **your own** JazzCash merchant account.
  The `9100` range is the place to practice the attacks; never point the exploit
  driver at a live gateway or someone else's merchant.
- The `node/` model uses `jc-integrity-9f3a1c` / `MC42918` as throwaway test values.
  Real credentials belong in env vars or `server-config.json` (0600), never in git.
