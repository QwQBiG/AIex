use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};

use ai_ex_inference::RequestIdentity;
use asyncband::latch::Latch;
use uuid::Uuid;

use super::*;

pub(super) type Registry = Arc<Mutex<HashMap<Uuid, Arc<RequestRecord>>>>;

const QUEUED: u8 = 0;
const ACTIVE: u8 = 1;
const SKIPPED: u8 = 2;

pub(crate) struct RequestRecord {
    identity: RequestIdentity,
    dispatch: AtomicU8,
    cancelled: Latch,
    finished: Latch,
}

impl RequestRecord {
    pub(crate) fn try_start(&self) -> bool {
        self.dispatch
            .compare_exchange(QUEUED, ACTIVE, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
            && self.cancelled.try_wait().is_err()
    }

    pub(crate) async fn cancelled(&self) {
        self.cancelled.wait().await;
    }

    async fn cancel(&self) {
        self.cancelled.count_down();
        // Only one side can claim a queued request. Leave ACTIVE set so
        // concurrent cancellers all wait for the same cleanup acknowledgment.
        if self
            .dispatch
            .compare_exchange(QUEUED, SKIPPED, Ordering::AcqRel, Ordering::Acquire)
            == Err(ACTIVE)
        {
            self.finished.wait().await;
        }
    }
}

pub(crate) struct RequestDone {
    requests: Registry,
    pub(crate) record: Arc<RequestRecord>,
}

pub(super) fn register(
    registry: &Registry,
    identity: RequestIdentity,
) -> Result<RequestDone, AppError> {
    let record = Arc::new(RequestRecord {
        identity,
        dispatch: AtomicU8::new(QUEUED),
        cancelled: Latch::new(1),
        finished: Latch::new(1),
    });
    let mut requests = registry
        .lock()
        .map_err(|_| files::error("native request registry unavailable"))?;
    if requests.contains_key(&identity.request_id) {
        return Err(AppError::invalid_transition(
            "native request ID is already in flight",
        ));
    }
    requests.insert(identity.request_id, record.clone());
    Ok(RequestDone {
        requests: registry.clone(),
        record,
    })
}

impl NativeWorkerPool {
    /// Cancels only this exact identity. It never unloads a model or affects a
    /// later session/generation, and active work is reaped before acknowledgement.
    pub async fn cancel(
        &self,
        selection: &ModelSelection,
        identity: RequestIdentity,
    ) -> Result<(), AppError> {
        identity.validate()?;
        let entry = self
            .inner
            .entries
            .lock()
            .map_err(|_| files::error("native worker registry unavailable"))?
            .get(&key(selection))
            .cloned();
        let Some(entry) = entry else {
            return Ok(());
        };
        let record = entry
            .requests
            .lock()
            .map_err(|_| files::error("native request registry unavailable"))?
            .get(&identity.request_id)
            .filter(|record| record.identity == identity)
            .cloned();
        if let Some(record) = record {
            record.cancel().await;
        }
        Ok(())
    }
}

impl Drop for RequestDone {
    fn drop(&mut self) {
        let id = self.record.identity.request_id;
        if let Ok(mut requests) = self.requests.lock()
            && requests
                .get(&id)
                .is_some_and(|record| Arc::ptr_eq(record, &self.record))
        {
            requests.remove(&id);
        }
        self.record.finished.count_down();
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Waker};

    use super::*;

    fn registered() -> RequestDone {
        register(
            &Registry::default(),
            RequestIdentity {
                session_id: Uuid::new_v4(),
                request_id: Uuid::new_v4(),
                generation: 1,
            },
        )
        .unwrap()
    }

    #[test]
    fn queued_cancellation_acknowledges_without_waiting_for_the_worker() {
        let done = registered();
        let mut cx = Context::from_waker(Waker::noop());
        assert!(pin!(done.record.cancel()).poll(&mut cx).is_ready());
        assert!(!done.record.try_start());
        assert!(pin!(done.record.cancelled()).poll(&mut cx).is_ready());
        assert!(pin!(done.record.cancel()).poll(&mut cx).is_ready());
    }

    #[test]
    fn every_active_canceller_waits_for_registry_cleanup() {
        let done = registered();
        let requests = done.requests.clone();
        let record = done.record.clone();
        assert!(record.try_start());
        let mut cx = Context::from_waker(Waker::noop());
        let mut first = pin!(record.cancel());
        let mut second = pin!(record.cancel());
        assert!(first.as_mut().poll(&mut cx).is_pending());
        assert!(second.as_mut().poll(&mut cx).is_pending());
        assert!(pin!(record.cancelled()).poll(&mut cx).is_ready());

        drop(done);
        assert!(requests.lock().unwrap().is_empty());
        assert!(first.poll(&mut cx).is_ready());
        assert!(second.poll(&mut cx).is_ready());
        assert!(pin!(record.cancel()).poll(&mut cx).is_ready());
    }
}
