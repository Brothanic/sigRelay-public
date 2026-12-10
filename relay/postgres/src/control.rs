//! Trusted host control, through a maintenance-role Store attached to the permit.
use super::*;
impl Store {
    /// Commit a host-validated generation change in admission order, then wake
    /// this device's subscriptions. No identifier or value is sent to the edge.
    /// The host owns certificate verification; SQL also refuses older generations.
    pub fn generation_changed(&mut self, device: [u8; 32], generation: u64) -> Result<(), Error> {
        self.device_control(device, Some(number(generation)?))
    }
    /// Delete device and cursor/entitlement rows in admission order, then wake.
    /// Repeated removal is safe, including when the device is already absent.
    pub fn device_removed(&mut self, device: [u8; 32]) -> Result<(), Error> {
        self.device_control(device, None)
    }
    fn device_control(&mut self, device: [u8; 32], generation: Option<i64>) -> Result<(), Error> {
        self.guarded(1, |s| s.device_control_gated(device, generation))
    }
    fn device_control_gated(
        &mut self,
        device: [u8; 32],
        generation: Option<i64>,
    ) -> Result<(), Error> {
        let permit = self.permit.as_ref().ok_or(Error::Disconnected)?;
        let mut tx = self.client.transaction().map_err(rejected)?;
        tx.run(crate::sql::reg::ADVISORY_LOCK).map_err(rejected)?;
        if !permit.healthy() {
            return Err(Error::Disconnected);
        }
        let count = if let Some(generation) = generation {
            tx.exec(
                crate::sql::reg::CONTROL_GENERATION,
                &[&&device[..], &generation],
            )
        } else {
            tx.exec(
                crate::sql::reg::CONTROL_DELETE_ENTITLEMENTS,
                &[&&device[..]],
            )
            .map_err(rejected)?;
            tx.exec(crate::sql::reg::CONTROL_DELETE_DEVICE, &[&&device[..]])
        }
        .map_err(rejected)?;
        if generation.is_some() && count != 1 {
            return Err(Error::Rejected);
        }
        tx.commit().map_err(rejected)?;
        // Routing is memory-only and bound by authorized FETCH. A global wake
        // would cause empty TLS pages on foreign accounts, leaking control timing.
        // Every routed wake has the same value-free Wake::Event representation.
        permit.wake.control(device)
    }
}
