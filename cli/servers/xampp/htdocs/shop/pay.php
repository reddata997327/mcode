<?php
session_start();
include 'include/config.php';

// no login gate on the payment page itself — order first, ask later (2020 style)
$id = $_GET['id'];
if (!isset($id) || $id == "") {
    header("Location: index.php");
    exit;
}

$res = mysqli_query($con, "SELECT * FROM product WHERE product_id=$id");
$row = mysqli_fetch_assoc($res);

$paid = false;
if ($row) {
    if ($_SERVER['REQUEST_METHOD'] == "POST") {
        // string-built INSERT; the transaction row carries no owner column,
        // so transactions.php can never do an ownership check (that's the point)
        $sql = "INSERT INTO transaction (product_id, user, amount, status, cart_time) VALUES ("
             . $row['product_id'] . ", '" . $_SESSION['user'] . "', " . $row['price'] . ", 'PENDING', NOW())";
        if (mysqli_query($con, $sql)) {
            $paid = true;
        } else {
            $error = mysqli_error($con);
        }
    }
}
mysqli_close($con);
?>
<!DOCTYPE html>
<html>
<head>
  <meta charset="utf-8">
  <title>Checkout &mdash; JazzCash Shop</title>
  <link rel="stylesheet" href="css/style.css">
</head>
<body>
<header><h1><a href="/shop/">JazzCash Shop</a></h1></header>
<main class="narrow">
<?php
if (!$row) {
    echo "<h2>Product not found</h2>";
    if ($error != "") {
        echo "<p class=\"err\">" . htmlspecialchars($error) . "</p>";
    }
    echo "<p><a href=\"index.php\">back to products</a></p>";
} else if ($paid) {
    echo "<h2>Order created</h2>";
    echo "<p>Your JazzCash transaction for <strong>" . htmlspecialchars($row['name']) . "</strong> is PENDING.</p>";
    echo "<p><a href=\"transactions.php\">see it in &laquo;my&raquo; transactions</a> (spoiler: everyone sees all of them)</p>";
} else {
    echo "<h2>Checkout</h2>";
    echo "<p>" . htmlspecialchars($row['name']) . " &mdash; PKR " . number_format($row['price'], 2) . "</p>";
    echo "<form method=\"post\" action=\"pay.php?id=" . $row['product_id'] . "\">";
    echo "<p><button type=\"submit\">Pay with JazzCash</button></p>";
    echo "</form>";
}
?>
</main>
</body>
</html>
