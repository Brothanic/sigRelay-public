//! Opt-in numeric timing observer. No identities, payloads or absolute clocks.
use super::*;
#[derive(Clone, Copy)]
pub enum TimingStage {
    Encrypt,
    Decrypt,
}
pub type TimingObserver = fn(TimingStage, u128);
impl<S: Store> Client<S> {
    pub(crate) fn timing_start(&self) -> Option<std::time::Instant> {
        self.observer.map(|_| std::time::Instant::now())
    }
    pub(crate) fn timing_finish(&self, stage: TimingStage, start: Option<std::time::Instant>) {
        if let (Some(observer), Some(start)) = (self.observer, start) {
            observer(stage, start.elapsed().as_micros());
        }
    }
    pub(crate) fn encrypt_attempt(
        &self,
        identity: SendIdentity,
        attempt: [u8; 32],
        content: &[u8],
        target: SendTarget<'_>,
    ) -> Result<Vec<u8>, Error> {
        let start = self.timing_start();
        let result = attempt_bytes(identity, attempt, content, target);
        self.timing_finish(TimingStage::Encrypt, start);
        result
    }
}
