-- BOOTSTRAP is event zero, once per publishing side. Inspect at most two rows
-- and a third-row corruption sentinel before applying any time predicate.
WITH chosen AS MATERIALIZED (
 (SELECT b.*, seq0 AS pos FROM relay.bootstrap_releases b
  WHERE queue0=$1 AND seq0>$2 AND seq0<=$3 ORDER BY seq0 LIMIT 3)
 UNION ALL
 (SELECT b.*, seq1 AS pos FROM relay.bootstrap_releases b
  WHERE queue1=$1 AND seq1>$2 AND seq1<=$3 ORDER BY seq1 LIMIT 3)
 ORDER BY pos LIMIT 3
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
ORDER BY b.pos
