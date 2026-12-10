//! MemoryPending (API freeze §7 L4 fixture): one view's ordered pending rows as a plain list,
//! the oracle the real `p` component is compared with. It applies a D-1 delta by its
//! definition (removes drop rows, a refresh replaces in place, a fresh id goes last) after
//! the same pure preflight, [`PendingDelta::check`].
use super::{Error, Id, PendingDelta, PendingOp};
use crate::Pending;
use sigrelay_protocol::messaging::SendIdentity;

/// Ordered rows of one view, bound to its messaging context and direction.
pub struct MemoryPending {
    pub context: [u8; 32],
    pub direction: u16,
    pub rows: Vec<Pending>,
}

impl MemoryPending {
    pub fn new(context: [u8; 32], direction: u16) -> Self {
        Self {
            context,
            direction,
            rows: Vec::new(),
        }
    }

    pub fn identities(&self) -> Vec<SendIdentity> {
        self.rows.iter().map(|r| r.identity).collect()
    }

    pub fn get(&self, id: &Id) -> Option<&Pending> {
        self.rows.iter().find(|r| r.identity.logical_id == *id)
    }

    /// Preflights `delta`, then applies it; a refusal changes nothing.
    pub fn apply(&mut self, delta: &PendingDelta) -> Result<(), Error> {
        let ops = delta.as_slice();
        let put = ops.iter().find_map(|op| match op {
            PendingOp::Put(p) => Some(p),
            PendingOp::Remove(_) => None,
        });
        let old = put.and_then(|p| self.get(&p.identity.logical_id));
        delta.check(&self.identities(), old, &self.context, self.direction)?;
        let removed = |r: &Pending| {
            ops.iter()
                .any(|op| matches!(op, PendingOp::Remove(id) if *id == r.identity.logical_id))
        };
        self.rows.retain(|r| !removed(r));
        if let Some(p) = put {
            let same = |r: &&mut Pending| r.identity.logical_id == p.identity.logical_id;
            match self.rows.iter_mut().find(same) {
                Some(slot) => *slot = p.clone(),
                None => self.rows.push(p.clone()),
            }
        }
        Ok(())
    }
}
