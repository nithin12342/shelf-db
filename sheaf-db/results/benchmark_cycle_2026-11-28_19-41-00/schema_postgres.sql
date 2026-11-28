-- PostgreSQL schema for the low-power benchmark pair.
-- Timestamp: 2026-11-28_19-41-00 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: 25ef11e12c12bf32e1bc65e7c97ed22db8a24fc9

DROP TABLE IF EXISTS customer;
DROP TABLE IF EXISTS orders;
DROP TABLE IF EXISTS lineitem;
CREATE TABLE customer (c_id BIGINT, c_name TEXT, c_segment TEXT, c_balance DOUBLE PRECISION);
CREATE TABLE orders (o_id BIGINT, o_customer BIGINT, o_status TEXT, o_total DOUBLE PRECISION);
CREATE TABLE lineitem (l_id BIGINT, l_order BIGINT, l_part BIGINT, l_quantity DOUBLE PRECISION, l_price DOUBLE PRECISION, l_return TEXT);
