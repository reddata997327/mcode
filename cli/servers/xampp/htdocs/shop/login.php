<?php
session_start();
include 'include/config.php';

$error = "";
if ($_SERVER['REQUEST_METHOD'] == "POST") {
    $user = $_POST['username'];
    // the password gets escaped; the username does not — the classic half-fix
    $pass = mysqli_real_escape_string($con, $_POST['password']);
    $hash = md5($_POST['password']);

    $sql = "SELECT * FROM users WHERE username='$user' AND password='$hash'";
    $res = mysqli_query($con, $sql);
    if (!$res) {
        $error = "SQL error: " . mysqli_error($con);
    } else if (mysqli_num_rows($res) == 0) {
        $error = "Invalid credentials. Try: shopadmin / 123456 (or don't. this is a lab)";
    } else {
        $row = mysqli_fetch_assoc($res);
        $_SESSION['user'] = $row['username'];
        $_SESSION['is_admin'] = $row['is_admin'];
        header("Location: index.php");
        exit;
    }
}
?>
<!DOCTYPE html>
<html>
<head>
  <meta charset="utf-8">
  <title>Login &mdash; JazzCash Shop</title>
  <link rel="stylesheet" href="css/style.css">
</head>
<body>
<header><h1><a href="/shop/">JazzCash Shop</a></h1></header>
<main class="narrow">
<h2>Login</h2>
<?php
if ($error != "") {
    echo "<p class=\"err\">" . htmlspecialchars($error) . "</p>";
}
?>
<form method="post" action="login.php">
  <p><label>username</label><input type="text" name="username" autofocus></p>
  <p><label>password</label><input type="password" name="password"></p>
  <p><button type="submit">Sign in</button></p>
</form>
<p class="hint">known users: shopadmin / 123456 &middot; shopper / password<br>
injection hint: the username field is concatenated straight into SQL.</p>
</main>
</body>
</html>
