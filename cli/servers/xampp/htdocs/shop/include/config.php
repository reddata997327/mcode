<?php
// include/config.php — exactly the shape the jazzcash-rest-api README tells
// you to fill in: hostname, username, password, database.
//
// The lab mysqld accepts ANY credentials on 127.0.0.1:3306, so root with an
// empty password is period-accurate for a XAMPP install.
$con = mysqli_connect("127.0.0.1", "root", "", "jazzcash_db");
if (!$con) {
    echo "DB connect failed: " . mysqli_connect_error();
    exit;
}
$base_url = "http://127.0.0.1:8080/shop";
?>
