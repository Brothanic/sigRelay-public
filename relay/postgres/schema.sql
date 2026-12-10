-- Development relay layout for I2/I4/I5/I6/I7/I10. No session or submitting device in custody.
-- META-042 catalog design 3.1, construction (a): the schemas and the three fixed domains come first. The
-- pool slots follow (pool.rs), then pool-later.sql and roles.sql. Domains have no pg_class row.
CREATE SCHEMA relay;
-- Reserved for the reviewed generation-pair design; no provisional anchor.
CREATE SCHEMA relay_maint;
REVOKE ALL ON SCHEMA relay_maint FROM PUBLIC,relay_serving;
CREATE DOMAIN relay.part_t AS smallint CHECK (VALUE BETWEEN 0 AND 2);
CREATE DOMAIN relay.nparts_t AS smallint CHECK (VALUE BETWEEN 1 AND 3);
CREATE DOMAIN relay.chunk_t AS bytea CHECK (octet_length(VALUE) BETWEEN 1 AND 8000);
-- Serving's slot privileges are stored at each slot's CREATE (design 3.1: no later GRANT versions a slot heap row).
-- pool-later.sql revokes this default again before any other relation exists.
ALTER DEFAULT PRIVILEGES IN SCHEMA relay GRANT SELECT, INSERT ON TABLES TO relay_serving;
