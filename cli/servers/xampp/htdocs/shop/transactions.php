<?php
session_start();
include 'include/config.php';

// auth check, but no ownership check: any logged-in user sees every
// transaction, and ?tid= takes any id (IDOR on t_id)
if (!isset($_SESSION['user'])) {
    header("Location: login.php");
    exit;
}

$tid = $_GET['tid'];
?>
<!DOCTYPE html>
<html>
<head>
  <meta charset="utf-8">
  <title>Transactions &mdash; JazzCash Shop</title>
  <link rel="stylesheet" href="css/style.css">
</head>
<body>
<header><h1><a href="/shop/">JazzCash Shop</a></h1>
<nav>logged in as <strong><?php echo $_SESSION['user']; ?></strong> &middot; <a href="logout.php">logout</a></nav>
</header>
<main>
<h2>Transactions</h2>
<table class="data">
<tr><th>t_id</th><th>product_id</th><th>user</th><th>amount</th><th>status</th><th>time</th></tr>
<?php
if (isset($tid) && $tid != "") {
    // IDOR target: no ownership filter on t_id
    $sql = "SELECT * FROM transaction WHERE t_id=$tid";
} else {
    $sql = "SELECT * FROM transaction ORDER BY t_id DESC";
}
$res = mysqli_query($con, $sql);
if ($res) {
    while ($row = mysqli_fetch_assoc($res)) {
        echo "<tr>";
        echo "<td>" . $row['t_id'] . "</td>";
        echo "<td>" . $row['product_id'] . "</td>";
        echo "<td>" . htmlspecialchars($row['user']) . "</td>";
        echo "<td>PKR " . number_format($row['amount'], 2) . "</td>";
        echo "<td>" . htmlspecialchars($row['status']) . "</td>";
        echo "<td>" . htmlspecialchars($row['cart_time']) . "</td>";
        echo "</tr>";
    }
} else {
    echo "<tr><td colspan=\"6\" class=\"err\">SQL error: " . htmlspecialchars(mysqli_error($con)) . "</td></tr>";
}
mysqli_close($con);
?>
</table>
<p class="hint">IDOR hint: <code>transactions.php?tid=1</code> &mdash; try ids above the row count too.</p>
</main>
</body>
</html>
