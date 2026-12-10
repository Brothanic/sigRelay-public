SELECT d.*
FROM relay.directions d
WHERE d.route=$1 AND d.sender=$2 AND d.eligible
  AND EXISTS (
    SELECT 1
    FROM relay.devices v
    JOIN relay.entitlements e USING(device)
    LEFT JOIN relay.directions incoming ON incoming.queue=e.queue
    WHERE v.account=$2 AND v.generation=$3 AND v.device=$4 AND v.enrollment=$5 AND v.enabled AND v.messaging
      AND pg_catalog.octet_length(e.grant_id)=16
      AND ((e.queue=d.mirror_queue AND
            (incoming.queue IS NULL OR (incoming.recipient=d.sender
             AND incoming.sender=d.recipient AND incoming.mirror_queue=d.queue)))
        OR (d.mirror_queue IS NULL AND d.sender=d.recipient AND e.queue=d.queue))
  )
