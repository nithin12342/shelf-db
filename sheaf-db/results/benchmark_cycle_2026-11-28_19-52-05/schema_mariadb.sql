-- MariaDB schema for the low-power benchmark pair.
-- Timestamp: 2026-11-28_19-52-05 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: 9b9ff85495043772a1d6958fb8496aea5bb4e258
DROP TABLE IF EXISTS customer;
DROP TABLE IF EXISTS orders;
DROP TABLE IF EXISTS lineitem;
CREATE TABLE customer (c_id BIGINT, c_name TEXT, c_segment TEXT, c_balance DOUBLE);
CREATE TABLE orders (o_id BIGINT, o_customer BIGINT, o_status TEXT, o_total DOUBLE);
CREATE TABLE lineitem (l_id BIGINT, l_order BIGINT, l_part BIGINT, l_quantity DOUBLE, l_price DOUBLE, l_return TEXT);
