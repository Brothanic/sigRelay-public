# Lessons from November 19–26, 2026

Source: November 2026 lessons memo on the shared build machine (sanitized excerpt).

1. Dispatch build work by machine capacity. Keep about four building lanes and
   use other workers for audits, designs and reviews that need no build slot.
2. Bring gate and infrastructure fixes to the head of a short merge queue.
   A refusal at the head can require replay and re-review of dependent entries.
3. Use merge trains when changes can safely share an exact-tip gate run.
4. Fix flaky timing checks at their source to reduce exclusive reruns.
5. Clean lane build targets after preserving approved candidates and receipts.
   Cargo targets account for much of the disk pressure.
6. Review and audit tooling before depending on it. Limit each tooling change
   to one coherent unit.
7. Check lane health mechanically for stale receipts, stopped workers, and
   batches without an independent process lifetime.
8. Give workers exact argument formats and clear limits on their authority.
