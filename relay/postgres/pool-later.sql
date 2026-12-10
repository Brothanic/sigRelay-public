-- META-042 catalog design 3.1 step 3: relations created after every slot heap. Every pool relation is PLAIN with
-- no TOAST and carries the padded reloptions (@PAD@ is the fixed 128-space pad) so that every later pg_class
-- tuple is longer than any heap-row residual. The slots' default privileges end here (schema.sql); these
-- relations get today's explicit grants (roles.sql).
ALTER DEFAULT PRIVILEGES IN SCHEMA relay REVOKE SELECT, INSERT ON TABLES FROM relay_serving;
CREATE TABLE relay.directions (
 route bytea STORAGE PLAIN NOT NULL, queue bytea STORAGE PLAIN NOT NULL,
 sender bytea STORAGE PLAIN NOT NULL, recipient bytea STORAGE PLAIN NOT NULL,
 seq bigint NOT NULL, ordinal bigint NOT NULL,
 retention bigint NOT NULL, eligible boolean NOT NULL,
 context bytea STORAGE PLAIN NOT NULL, item bytea STORAGE PLAIN NOT NULL, key_id bytea STORAGE PLAIN NOT NULL,
 k0 bigint NOT NULL, k1 bigint NOT NULL, direction integer NOT NULL,
 mirror_queue bytea STORAGE PLAIN,
 PRIMARY KEY (route) WITH (fillfactor='@PAD@90'), UNIQUE (queue) WITH (fillfactor='@PAD@90')
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
CREATE TABLE relay.devices (
 device bytea STORAGE PLAIN NOT NULL, account bytea STORAGE PLAIN NOT NULL, generation bigint NOT NULL,
 enabled boolean NOT NULL, messaging boolean NOT NULL, enrollment bytea STORAGE PLAIN NOT NULL,
 PRIMARY KEY (device) WITH (fillfactor='@PAD@90')
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
CREATE TABLE relay.entitlements (
 device bytea STORAGE PLAIN NOT NULL, queue bytea STORAGE PLAIN NOT NULL, enrolled bigint NOT NULL,
 cursor_seq bigint NOT NULL, cursor_ordinal bigint NOT NULL, grant_id bytea STORAGE PLAIN NOT NULL,
 PRIMARY KEY (device,queue) WITH (fillfactor='@PAD@90')
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
CREATE TABLE relay.replay (
 route bytea STORAGE PLAIN NOT NULL, logical bytea STORAGE PLAIN NOT NULL, seq bigint NOT NULL,
 ordinal bigint NOT NULL, deadline bigint NOT NULL, expires bigint NOT NULL,
 PRIMARY KEY (route,logical) WITH (fillfactor='@PAD@90')
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
-- One I7 record owns both indexed A.4s and their signed BOOTSTRAP A.2.
CREATE TABLE relay.bootstrap_releases (
 queue0 bytea STORAGE PLAIN NOT NULL, seq0 bigint NOT NULL, marker0 bytea STORAGE PLAIN NOT NULL,
 queue1 bytea STORAGE PLAIN NOT NULL, seq1 bigint NOT NULL, marker1 bytea STORAGE PLAIN NOT NULL,
 item bytea STORAGE PLAIN NOT NULL, released_at bigint NOT NULL, retain_through bigint,
 PRIMARY KEY (queue0,seq0) WITH (fillfactor='@PAD@90'),
 CONSTRAINT bootstrap_releases_reverse_key UNIQUE (queue1,seq1) WITH (fillfactor='@PAD@90'),
 CHECK (octet_length(queue0)=32), CHECK (octet_length(queue1)=32), CHECK (queue0<>queue1),
 CHECK (seq0>0), CHECK (seq1>0),
 CHECK (octet_length(marker0)=132), CHECK (octet_length(marker1)=132), CHECK (octet_length(item)=4949),
 CHECK (released_at>=0), CHECK ((retain_through-released_at)/86400000>=31)
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
-- Holding tables: the same columns as their mutable table, no constraints beyond NOT NULL (design 3.6).
CREATE TABLE relay_maint.h_directions (
 route bytea STORAGE PLAIN NOT NULL, queue bytea STORAGE PLAIN NOT NULL,
 sender bytea STORAGE PLAIN NOT NULL, recipient bytea STORAGE PLAIN NOT NULL,
 seq bigint NOT NULL, ordinal bigint NOT NULL,
 retention bigint NOT NULL, eligible boolean NOT NULL,
 context bytea STORAGE PLAIN NOT NULL, item bytea STORAGE PLAIN NOT NULL, key_id bytea STORAGE PLAIN NOT NULL,
 k0 bigint NOT NULL, k1 bigint NOT NULL, direction integer NOT NULL,
 mirror_queue bytea STORAGE PLAIN
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
CREATE TABLE relay_maint.h_devices (
 device bytea STORAGE PLAIN NOT NULL, account bytea STORAGE PLAIN NOT NULL, generation bigint NOT NULL,
 enabled boolean NOT NULL, messaging boolean NOT NULL, enrollment bytea STORAGE PLAIN NOT NULL
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
CREATE TABLE relay_maint.h_entitlements (
 device bytea STORAGE PLAIN NOT NULL, queue bytea STORAGE PLAIN NOT NULL, enrolled bigint NOT NULL,
 cursor_seq bigint NOT NULL, cursor_ordinal bigint NOT NULL, grant_id bytea STORAGE PLAIN NOT NULL
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
CREATE TABLE relay_maint.h_replay (
 route bytea STORAGE PLAIN NOT NULL, logical bytea STORAGE PLAIN NOT NULL, seq bigint NOT NULL,
 ordinal bigint NOT NULL, deadline bigint NOT NULL, expires bigint NOT NULL
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
CREATE TABLE relay_maint.h_bootstrap_releases (
 queue0 bytea STORAGE PLAIN NOT NULL, seq0 bigint NOT NULL, marker0 bytea STORAGE PLAIN NOT NULL,
 queue1 bytea STORAGE PLAIN NOT NULL, seq1 bigint NOT NULL, marker1 bytea STORAGE PLAIN NOT NULL,
 item bytea STORAGE PLAIN NOT NULL, released_at bigint NOT NULL, retain_through bigint
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
-- Round record pair (design 3.6; accepted 2.1 fields plus att_end, exp_cov_t and the mutable-rebuild marker).
CREATE TABLE relay_maint.round_a (
 gen bigint NOT NULL, seq bigint NOT NULL,
 cov_e_ms bigint NOT NULL, cov_boot bytea STORAGE PLAIN NOT NULL, cov_w_ms bigint NOT NULL, cov_t_ms bigint NOT NULL,
 cov_xid_b bigint NOT NULL,
 hw_e_ms bigint NOT NULL, hw_boot bytea STORAGE PLAIN NOT NULL, hw_w_ms bigint NOT NULL, hw_t_ms bigint NOT NULL,
 missed bigint NOT NULL, missed_seq bigint NOT NULL, clock_anomalies bigint NOT NULL,
 att_end bigint NOT NULL, exp_cov_t bigint NOT NULL, mrb_table smallint NOT NULL, mrb_phase smallint NOT NULL
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
CREATE TABLE relay_maint.round_b (
 gen bigint NOT NULL, seq bigint NOT NULL,
 cov_e_ms bigint NOT NULL, cov_boot bytea STORAGE PLAIN NOT NULL, cov_w_ms bigint NOT NULL, cov_t_ms bigint NOT NULL,
 cov_xid_b bigint NOT NULL,
 hw_e_ms bigint NOT NULL, hw_boot bytea STORAGE PLAIN NOT NULL, hw_w_ms bigint NOT NULL, hw_t_ms bigint NOT NULL,
 missed bigint NOT NULL, missed_seq bigint NOT NULL, clock_anomalies bigint NOT NULL,
 att_end bigint NOT NULL, exp_cov_t bigint NOT NULL, mrb_table smallint NOT NULL, mrb_phase smallint NOT NULL
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
-- Window map pair: kind 0 is the bootstrap-facts header, kind 1 one row per slot (state, FIFO, class, window,
-- the slot heap row's recorded ctid), kind 2 one row per recorded heap-row page (its header and line pointers).
CREATE TABLE relay_maint.map_a (
 gen bigint NOT NULL, kind smallint NOT NULL, id integer NOT NULL, state smallint NOT NULL, fifo bigint NOT NULL,
 cls smallint NOT NULL, win bigint NOT NULL, ctid_blk integer NOT NULL, ctid_off smallint NOT NULL,
 facts bytea STORAGE PLAIN NOT NULL,
 PRIMARY KEY (kind,id) WITH (fillfactor='@PAD@90')
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
CREATE TABLE relay_maint.map_b (
 gen bigint NOT NULL, kind smallint NOT NULL, id integer NOT NULL, state smallint NOT NULL, fifo bigint NOT NULL,
 cls smallint NOT NULL, win bigint NOT NULL, ctid_blk integer NOT NULL, ctid_off smallint NOT NULL,
 facts bytea STORAGE PLAIN NOT NULL,
 PRIMARY KEY (kind,id) WITH (fillfactor='@PAD@90')
) WITH (autovacuum_enabled=false, fillfactor='@PAD@100');
-- The Rust migration sets statistics target 0 on every column in this same transaction.
