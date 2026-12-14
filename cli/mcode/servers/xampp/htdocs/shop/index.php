<?php include 'include/config.php'; ?>
<!DOCTYPE html>
<html>
<head>
  <meta charset="utf-8">
  <title>JazzCash Shop &mdash; products</title>
  <link rel="stylesheet" href="css/style.css">
</head>
<body>
<header><h1><a href="/shop/">JazzCash Shop</a></h1>
<nav>
<?php
session_start();
if (isset($_SESSION['user'])) {
    echo "logged in as <strong>" . $_SESSION['user'] . "</strong> &middot; ";
    echo "<a href=\"transactions.php\">my transactions</a> &middot; ";
    echo "<a href=\"logout.php\">logout</a>";
} else {
    echo "<a href=\"login.php\">login</a>";
}
?>
</nav>
</header>
<main>
<h2>Products</h2>
<div class="grid">
<?php
$res = mysqli_query($con, "SELECT * FROM product WHERE status=1 ORDER BY product_id");
while ($row = mysqli_fetch_assoc($res)) {
    echo "<div class=\"product\">";
    echo "<h3><a href=\"pay.php?id=" . $row['product_id'] . "\">" . htmlspecialchars($row['name']) . "</a></h3>";
    echo "<p>" . htmlspecialchars($row['description']) . "</p>";
    echo "<p class=\"price\">PKR " . number_format($row['price'], 2) . "</p>";
    echo "<p><a class=\"buy\" href=\"pay.php?id=" . $row['product_id'] . "\">Buy with JazzCash</a></p>";
    echo "</div>";
}
mysqli_close($con);
?>
</div>
</main>
<footer><small>jazzcash-rest-api demo &mdash; XAMPP lab edition. Deliberately vulnerable.</small></footer>
</body>
</html>
