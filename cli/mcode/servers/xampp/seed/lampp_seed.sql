-- lampp seed — the jazzcash_db dump from the hack-range payments app,
-- prefixed with the CREATE DATABASE / USE the phpMyAdmin export assumes.
-- Imported automatically by mysqld on first boot (empty datadir).

CREATE DATABASE IF NOT EXISTS `jazzcash_db`;
USE `jazzcash_db`;

-- phpMyAdmin SQL Dump (from servers/hack-range/payments/php/database)
-- Server version: 10.1.37-MariaDB

SET SQL_MODE = "NO_AUTO_VALUE_ON_ZERO";
SET AUTOCOMMIT = 0;
START TRANSACTION;

CREATE TABLE `product` (
  `product_id` int(11) NOT NULL,
  `name` varchar(255) NOT NULL,
  `description` text NOT NULL,
  `image` varchar(255) NOT NULL,
  `price` float(10,2) NOT NULL,
  `status` int(1) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=latin1;

INSERT INTO `product` (`product_id`, `name`, `description`, `image`, `price`, `status`) VALUES
(1, 'Mens Shoes', 'Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry''s standard dummy', 'images/1.jpg', 10.00, 1),
(2, 'Ladies Dress', 'Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry''s standard dummy', 'images/2.jpg', 20.00, 1),
(3, 'Drone 360', 'Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry''s standard dummy', 'images/3.jpg', 30.00, 1),
(4, 'Power Laptop', 'Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry''s standard dummy', 'images/4.jpg', 50.00, 1);

ALTER TABLE `product`
  ADD PRIMARY KEY (`product_id`);

ALTER TABLE `product`
  MODIFY `product_id` int(11) NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=5;
COMMIT;

-- lab extra: a transactions table the shop app writes to (period-appropriate
-- md5 password store so the login tier behaves like a 2020 XAMPP app)
CREATE TABLE IF NOT EXISTS `transaction` (
  `t_id` int(11) NOT NULL AUTO_INCREMENT,
  `product_id` int(11) NOT NULL,
  `user` varchar(100) NOT NULL,
  `amount` float(10,2) NOT NULL,
  `status` varchar(20) NOT NULL DEFAULT 'PENDING',
  `cart_time` datetime NOT NULL,
  PRIMARY KEY (`t_id`)
) ENGINE=InnoDB DEFAULT CHARSET=latin1;

CREATE TABLE IF NOT EXISTS `users` (
  `id` int(11) NOT NULL AUTO_INCREMENT,
  `username` varchar(64) NOT NULL,
  `password` varchar(64) NOT NULL,
  `is_admin` int(1) NOT NULL DEFAULT 0,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=latin1;

INSERT INTO `users` (`username`, `password`, `is_admin`) VALUES
('shopadmin', 'e10adc3949ba59abbe56e057f20f883e', 1),
('shopper', '5f4dcc3b5aa765d61d8327deb882cf99', 0);
