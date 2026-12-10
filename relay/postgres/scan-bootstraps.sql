-- Restore has finished. Check the actual I4 pair for every row in PK order.
WITH chosen AS MATERIALIZED (
 SELECT * FROM relay.bootstrap_releases
 WHERE (queue0,seq0)>($1,$2) ORDER BY queue0,seq0 LIMIT 32
)
SELECT b.*, d0.context AS context0, d0.seq AS head0, d1.context AS context1, d1.seq AS head1
FROM chosen b
LEFT JOIN LATERAL (
 SELECT context, seq, sender, recipient FROM relay.directions
 WHERE queue=b.queue0 AND direction=33536 AND mirror_queue=b.queue1 LIMIT 1
) d0 ON true
LEFT JOIN LATERAL (
 SELECT context, seq FROM relay.directions
 WHERE queue=b.queue1 AND direction=33537 AND mirror_queue=b.queue0
 AND sender=d0.recipient AND recipient=d0.sender LIMIT 1
) d1 ON true
ORDER BY b.queue0,b.seq0
