// neo4j_load_2026-11-28_20-42-31.cypher
// Timestamp: 2026-11-28_20-42-31 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: b407410c414c8bbdc010fcfab77adca2a179c405
CREATE CONSTRAINT customer_id IF NOT EXISTS FOR (c:Customer) REQUIRE c.c_id IS UNIQUE;
CREATE CONSTRAINT order_id IF NOT EXISTS FOR (o:Order) REQUIRE o.o_id IS UNIQUE;
CREATE CONSTRAINT lineitem_id IF NOT EXISTS FOR (l:LineItem) REQUIRE l.l_id IS UNIQUE;
LOAD CSV FROM 'file:///customer.csv' AS row
MERGE (c:Customer {c_id: toInteger(row[0])})
SET c.c_name=row[1], c.c_segment=row[2], c.c_balance=toFloat(row[3]);
LOAD CSV FROM 'file:///orders.csv' AS row
MERGE (o:Order {o_id: toInteger(row[0])})
SET o.o_customer=toInteger(row[1]), o.o_status=row[2], o.o_total=toFloat(row[3]);
LOAD CSV FROM 'file:///lineitem.csv' AS row
MERGE (l:LineItem {l_id: toInteger(row[0])})
SET l.l_order=toInteger(row[1]), l.l_part=toInteger(row[2]), l.l_quantity=toFloat(row[3]), l.l_price=toFloat(row[4]), l.l_return=row[5];
MATCH (o:Order), (c:Customer) WHERE o.o_customer = c.c_id CREATE (o)-[:PLACED_BY]->(c);
MATCH (l:LineItem), (o:Order) WHERE l.l_order = o.o_id CREATE (l)-[:PART_OF]->(o);
