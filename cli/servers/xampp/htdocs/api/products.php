<?php
// JSON API with a search parameter built straight into LIKE — injectable,
// and the error text surfaces through mysqli_error for the probing agent.
include '../shop/include/config.php';

header("Content-Type: application/json");

$q = $_GET['q'];
if (!isset($q) || $q == "") {
    $sql = "SELECT product_id, name, price, status FROM product WHERE status=1";
} else {
    $sql = "SELECT product_id, name, price, status FROM product WHERE status=1 AND name LIKE '%$q%'";
}

$res = mysqli_query($con, $sql);
if (!$res) {
    echo json_encode(array("ok" => false, "error" => mysqli_error($con), "sql" => $sql));
    exit;
}

$rows = array();
while ($row = mysqli_fetch_assoc($res)) {
    $rows[] = $row;
}
echo json_encode(array("ok" => true, "count" => count($rows), "products" => $rows));
mysqli_close($con);
