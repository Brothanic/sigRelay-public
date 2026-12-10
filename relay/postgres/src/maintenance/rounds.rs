//! META042 C4b maintenance over the pool (catalog design 3.3, 3.5, 3.7, 3.10): every block under the exclusive gate
//! with the catalog VACUUM epilogue and `catalog_dirty`, the online tripwire and the re-anchor; the map pair with
//! assignments; the per-round raw L check. Blocks run unaligned (C5b aligns their XIDs). The round's work list is
//! `attempt` (C5a).
use super::*;
use crate::custody::{self, layout, Shared};
use crate::round::worklist::{self, SlotState};

/// Counters for tests and qualification; no identifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PoolStats {
    /// Completed canonicalizations (expiry, in-flight, the owed FREE head, and the old slot of every move).
    pub canonicalized: u64,
    /// Completed expiry canonicalizations (work-list item 2).
    pub expired: u64,
    /// Completed frontier moves (T1 plus the old slot's canonicalization).
    pub moves: u64,
    /// Completed mutable phase-marker rebuilds (one per table).
    pub mutable_rebuilds: u64,
    /// Completed record-pair rebuilds.
    pub record_rebuilds: u64,
    /// Round attempts started, and final transactions committed (anchor advanced).
    pub attempts: u64,
    pub rounds: u64,
    /// Miss writes (accepted 2.1 rule 1).
    pub misses: u64,
    /// Rounds whose free freezes, data-slot freezes and catalog quiesce completed.
    pub free_freezes: u64,
    pub data_freezes: u64,
    pub quiesces: u64,
    /// Windows assigned a slot by a map rebuild.
    pub assigned: u64,
    /// C6: R2 stale-pair completions (Q3 blocks).
    pub stale_completions: u64,
    /// Completed map-pair rebuilds.
    pub map_rebuilds: u64,
    /// Capacity model violations found at a re-anchor (each the fixed alarm; the slot is blocked).
    pub capacity_alarms: u64,
    /// Fixed alarms from inconsistent serving fetches (3.10).
    pub fetch_alarms: u64,
    /// Passing per-round raw L checks.
    pub raw_checks: u64,
    /// Failed epilogues (`catalog_dirty` set with serving closed).
    pub dirty_epilogues: u64,
    /// C5b: XID plans begun, blocks that passed every XID check at their position, and XID failures (each the fixed
    /// alarm and a failed attempt).
    pub xid_plans: u64,
    pub positioned: u64,
    pub xid_failures: u64,
}

impl Maintenance {
    /// Labelled test configuration (design 3.3: tests inject a short retention menu, labelled; 3.10: a small test
    /// `S_max`, or `S_fix` forced to 0 for the model-violation fixture). Production uses `Maintenance::default()`.
    #[doc(hidden)]
    pub fn with_config(config: custody::Config) -> Self {
        let clocks = Arc::new(host::Clocks::default());
        Self {
            completed: [None; REWRITE.len()],
            healthy: false,
            permit: Permit {
                deadline: Arc::new(std::sync::Mutex::new(None)),
                clocks: clocks.clone(),
                wake: events::Hub::default(),
                gate: gate::Gate::new(gate::TIMES),
                pool: Arc::new(Shared::default()),
            },
            layout: None,
            config,
            facts: None,
            catalog_dirty: false,
            map_dirty: false,
            dirty_head: None,
            startup_head: false,
            operator: None,
            worker_refusals: 0,
            canon_failures: retries::Streaks::default(),
            reconcile: false,
            server: None,
            stale_record: false,
            stale_map: false,
            stats: PoolStats::default(),
            anchor: None,
            retry: true,
            last_reading: None,
            anomalies: 0,
            clocks,
            #[cfg(feature = "test-hooks")]
            test_host: None,
            startup_sweep: false,
            deferred: None,
            swept_at: None,
            #[cfg(feature = "test-hooks")]
            frontier: None,
            #[cfg(feature = "test-hooks")]
            inject: None,
            #[cfg(feature = "test-hooks")]
            on_fault: None,
            failed_step: None,
            #[cfg(feature = "test-hooks")]
            fail_q3: false,
            att_end: 0,
            xids: None,
            #[cfg(feature = "test-hooks")]
            timings: Vec::new(),
            #[cfg(feature = "test-hooks")]
            cross_retry: false,
            #[cfg(feature = "test-hooks")]
            worker_refused_blocks: 0,
        }
    }
    /// Labelled test fault (`test-hooks` builds only, C4B-SOL-03): the next map rebuild fails at Q3, after Q2.
    #[cfg(feature = "test-hooks")]
    pub fn fail_next_map_q3(&mut self) {
        self.fail_q3 = true;
    }
    #[cfg(feature = "test-hooks")]
    fn q3_fault(&mut self) -> bool {
        std::mem::take(&mut self.fail_q3)
    }
    #[cfg(not(feature = "test-hooks"))]
    fn q3_fault(&mut self) -> bool {
        false
    }
    /// Test view (`test-hooks`, META042 C7b defect 8): blocks refused because a background worker stayed for the drain
    /// bound, in total since this process started.
    #[cfg(feature = "test-hooks")]
    pub fn worker_refused_blocks(&self) -> u64 {
        self.worker_refused_blocks
    }
    /// Pool maintenance counters (design 6.3) and fixed serving fetch alarms (3.10).
    pub fn pool_stats(&self) -> PoolStats {
        PoolStats {
            fetch_alarms: self
                .permit
                .pool
                .fetch_alarms
                .load(std::sync::atomic::Ordering::Relaxed),
            ..self.stats
        }
    }
    /// Test view: the ACTIVE slot of the window an admission at relay time `t` with retention `r` targets.
    #[doc(hidden)]
    pub fn active_slot(&self, retention_ms: i64, t_ms: i64) -> Option<u32> {
        let class = self.config.menu.iter().position(|r| *r == retention_ms)?;
        let w = worklist::window(t_ms, retention_ms).ok()?;
        self.permit.pool.active((class, w))
    }
    /// Test view: the failed-canonicalization streak of `slot` in its current occupancy (CAPMOVE rounds 4 and 5).
    #[doc(hidden)]
    pub fn canon_streak(&self, slot: u32) -> u32 {
        self.permit
            .pool
            .with(|live| Ok(self.canon_failures.count(slot, live.pool.state(slot))))
            .unwrap_or(0)
    }
    /// Test view: a slot's capacity counter and whether a model violation blocked it.
    #[doc(hidden)]
    pub fn slot_counter(&self, slot: u32) -> Option<(u64, bool)> {
        self.permit.pool.counter(slot)
    }

    /// One maintenance block (C3's exclusive hold) with the pool's obligations inside the same hold:
    /// - a pending `catalog_dirty` VACUUM first, before the block's statements (3.5); if it fails the block does not
    ///   run;
    /// - for a versioning block, the catalog VACUUM after its statements on every path (success, failure, aborted
    ///   versioning statements), retried once as the epilogue; a failed epilogue sets `catalog_dirty` and closes
    ///   serving before the hold is released; then the online tripwire (L broken is the operator state);
    /// - after every block, the re-anchor of each slot charged since its last anchor (3.10).
    pub(super) fn block<R>(
        &mut self,
        store: &mut Store,
        versioning: bool,
        op: impl FnOnce(&mut Client, &Shared) -> Result<R, Error>,
    ) -> Result<R, Error> {
        // C6-SOL-02: no block (and no alignment, burn or backend check) after an operator state latched, also later in
        // the cycle that latched it.
        self.stopped()?;
        let gate = self.permit.gate.clone();
        let shared = self.permit.pool.clone();
        let deadline = self.permit.deadline.clone();
        let facts = self.facts.clone();
        let mut dirty = self.catalog_dirty;
        let mut epilogue_failed = false;
        let mut broken = false;
        let mut alarms = 0u32;
        let close = || {
            if let Ok(mut d) = deadline.lock() {
                *d = None;
            }
        };
        // C6 (3.6): a server instance other than the one startup validated means a restart this process did not
        // recover from: close serving and refuse every block until a new startup.
        if let Some(server) = self.server {
            if blocks::server_start(&mut store.client)? != server {
                gate.close();
                self.reconcile = true;
                return Err(Error::Disconnected);
            }
        }
        // C5b: a block inside an attempt's XID plan runs at its position (`xids`); the cut and the sweep do not.
        #[cfg(feature = "test-hooks")]
        let block_index = self.xids.as_ref().map(|plan| plan.i);
        // B2-D1: whether this is the attempt's first positioned block (a deferred sweep follows its release).
        let first = self.xids.as_ref().is_some_and(|plan| plan.i == 0);
        let mut pos = self.position()?;
        let mut unpositioned = blocks::Unpositioned;
        let t = pos.as_ref().map(|p| p.t);
        let mut forced = None;
        let align: &mut dyn blocks::Align = match pos.as_mut() {
            Some(p) => p,
            None => &mut unpositioned,
        };
        let mut check = blocks::BackendCheck::NotRun;
        let attempt = self.stats.attempts;
        let out = blocks::block(
            &mut store.client,
            &gate,
            BLOCK_POLICY,
            align,
            &mut check,
            |c| {
                crate::crash::mark("block.start", attempt, t);
                if dirty {
                    if let Err(e) = catalog_vacuum(c) {
                        // C7b ASTRA-03: the block ends here; its end mark keeps the active block exact.
                        crate::crash::mark("block.end", attempt, t);
                        return Err(e);
                    }
                    dirty = false;
                    gate.set_catalog_dirty(false);
                }
                c.position(t);
                let result = op(c, &shared);
                forced = Some(xids::end_check(c, t));
                let mut tail = Ok(());
                if versioning {
                    // C6: an injected failure just before the per-block VACUUM (3.5); the VACUUM below is its epilogue.
                    if let Err(e) = crate::crash::point("block.before_catalog_vacuum") {
                        tail = Err(e);
                    }
                    // META042 C7b defect 7 (`test-hooks` only): the epilogue VACUUM does not run.
                    let skip = crate::defect::on(crate::defect::Defect::NoBlockVacuum);
                    if !skip && catalog_vacuum(c).is_err() && catalog_vacuum(c).is_err() {
                        dirty = true;
                        epilogue_failed = true;
                        gate.set_catalog_dirty(true);
                        close();
                        tail = Err(Error::Rejected);
                    } else if let Some(f) = &facts {
                        match layout::tripwire(c, f) {
                            Ok(true) => {}
                            Ok(false) => {
                                broken = true;
                                close();
                                tail = Err(Error::Rejected);
                            }
                            Err(e) => tail = Err(e),
                        }
                    }
                }
                match custody::reanchor(c, &shared) {
                    Ok(n) => alarms = n,
                    Err(e) => tail = tail.and(Err(e)),
                }
                crate::crash::mark("block.end", attempt, t);
                let r = result?;
                tail.map(|()| r)
            },
        );
        self.catalog_dirty = dirty;
        // C6-D2: the persistent background-worker refusal (3.5, 3.8).
        match check {
            blocks::BackendCheck::Passed => self.worker_refusals = 0,
            blocks::BackendCheck::Refused(blocks::Offence::Worker) => {
                #[cfg(feature = "test-hooks")]
                {
                    self.worker_refused_blocks = self.worker_refused_blocks.saturating_add(1);
                }
                self.worker_refusals = self.worker_refusals.saturating_add(1);
                if self.worker_refusals >= WORKER_REFUSALS {
                    self.operator = Some(OperatorState::Worker);
                    close();
                }
            }
            _ => {}
        }
        let aligned = match pos {
            Some(p) => self.positioned(p, forced),
            None => Ok(()),
        };
        if epilogue_failed {
            self.stats.dirty_epilogues = self.stats.dirty_epilogues.saturating_add(1);
        }
        if broken {
            self.operator = Some(OperatorState::LayoutL);
        }
        // The fixed alarm (model violation): the slot is blocked; this cycle fails, later ones proceed.
        self.stats.capacity_alarms = self.stats.capacity_alarms.saturating_add(u64::from(alarms));
        #[cfg(feature = "test-hooks")]
        crate::observations::block_outcome(block_index, &out, &aligned, alarms, check);
        let r = out.and_then(|r| r)?;
        aligned?;
        if alarms > 0 {
            return Err(Error::Rejected);
        }
        if first && t.is_some() {
            self.deferred_sweep(store);
        }
        Ok(r)
    }

    /// Work-list item 4 (3.3, 3.6): every `(class, window)` with `⌊(n + r)/W⌋ ≤ w ≤ ⌊(n + A + r)/W⌋` without a slot
    /// takes the FREE head; the map pair is rebuilt with them (every round when `force`, design 6.3; otherwise when
    /// something is assigned or the map changed). An empty free list is the fixed alarm and a failed block.
    pub(super) fn assign(&mut self, store: &mut Store, n: i64, force: bool) -> Result<(), Error> {
        let (assign, authority) = self.permit.pool.with(|live| {
            if self.head_owed() {
                return Ok((Vec::new(), live.authority));
            }
            let mut pool = live.pool.clone();
            let mut out = Vec::new();
            for key in worklist::assignable(&live.config.menu, n).map_err(rejected)? {
                if pool.active_slot(key).is_none() {
                    out.push((
                        pool.take_head(SlotState::Active(key)).map_err(rejected)?,
                        key,
                    ));
                }
            }
            Ok((out, live.authority))
        })?;
        if assign.is_empty() && !self.map_dirty && !force {
            return Ok(());
        }
        // C4B-SOL-03: the rebuild stays pending until the whole block succeeds, so a failure after Q2 (the stale
        // pair) is retried by the next tick even when no assignment is due any more.
        self.map_dirty = true;
        let fail_q3 = self.q3_fault();
        let out = self.block(store, true, |c, shared| {
            custody::map::rebuild(
                c,
                authority,
                &assign,
                &mut |next, measured| {
                    shared.with_mut(|live| {
                        live.authority = next;
                        for (slot, key) in &assign {
                            if live
                                .pool
                                .take_head(SlotState::Active(*key))
                                .map_err(rejected)?
                                != *slot
                            {
                                return Err(Error::Rejected);
                            }
                            // A newly assigned slot's counter starts at its allocation measured inside Q2 (errata
                            // A5), installed with the assignment, so it is anchored even if Q3 then fails.
                            let bytes = *measured.get(slot).ok_or(Error::Rejected)?;
                            let counter = live
                                .counters
                                .get_mut(usize::try_from(*slot).map_err(rejected)?)
                                .ok_or(Error::Rejected)?;
                            *counter = crate::capacity::Counter::start(bytes);
                        }
                        Ok(())
                    })
                },
                fail_q3,
            )
        });
        // C6: authority moved at Q2's commit; a failure after it (Q3) leaves a stale table for R2's Q3. A complete
        // rebuild's Q1 empties a stale table too.
        let moved = self
            .permit
            .pool
            .with(|live| Ok(live.authority != authority))?;
        self.stale_map = if out.is_ok() {
            false
        } else {
            self.stale_map || moved
        };
        out?;
        self.map_dirty = self.head_owed();
        self.stats.map_rebuilds = self.stats.map_rebuilds.saturating_add(1);
        let assigned = u64::try_from(assign.len()).map_err(rejected)?;
        self.stats.assigned = self.stats.assigned.saturating_add(assigned);
        Ok(())
    }

    /// The per-round raw L check (3.1, 3.8): a persistent mismatch after one re-read is the operator state.
    pub(super) fn raw_check(&mut self, store: &mut Store) -> Result<(), Error> {
        let facts = self.facts.clone().ok_or(Error::Rejected)?;
        if layout::raw_check(&mut store.client, &facts)? {
            self.stats.raw_checks = self.stats.raw_checks.saturating_add(1);
            Ok(())
        } else {
            self.operator = Some(OperatorState::LayoutL);
            self.revoke()?;
            Err(Error::Rejected)
        }
    }
}

/// The per-block catalog VACUUM (3.5): assigns no XID (`TRUNCATE OFF`), no LP_DEAD stubs (`INDEX_CLEANUP ON`).
fn catalog_vacuum(c: &mut Client) -> Result<(), Error> {
    c.run(crate::sql::reg::PG_CLASS_VACUUM).map_err(rejected)
}
