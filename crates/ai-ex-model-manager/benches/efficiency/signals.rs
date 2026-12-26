//! Single-threaded signal costs, excluding registry lookups and worker I/O.

use std::hint::black_box;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::task::{Context, Waker};

use asyncband::latch::Latch;
use tokio::sync::{oneshot, watch};

pub(super) fn run() {
    super::compare(
        "signal_two_listeners",
        &mut [("watch", &mut watch_signal), ("latch", &mut latch_signal)],
    );
    for (name, cancel) in [("request_complete", false), ("request_cancel", true)] {
        super::compare(
            name,
            &mut [
                ("watch", &mut || watch_request(cancel)),
                ("latch", &mut || latch_request(cancel)),
            ],
        );
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    super::compare(
        "signal_two_tasks",
        &mut [
            ("watch", &mut || runtime.block_on(scheduled_watch())),
            ("latch", &mut || runtime.block_on(scheduled_latch())),
        ],
    );
}

fn spawn_waiter(
    wait: impl Future<Output = ()> + Send + 'static,
) -> (oneshot::Receiver<()>, tokio::task::JoinHandle<()>) {
    let (ready, started) = oneshot::channel();
    let task = tokio::spawn(async move {
        // On this single thread the sender can only resume after wait is polled.
        ready.send(()).unwrap();
        wait.await;
    });
    (started, task)
}

async fn scheduled_watch() {
    let (sender, mut first) = watch::channel(false);
    let mut second = first.clone();
    let (a, one) = spawn_waiter(async move { first.changed().await.unwrap() });
    let (b, two) = spawn_waiter(async move { second.changed().await.unwrap() });
    a.await.unwrap();
    b.await.unwrap();
    assert!(!sender.send_replace(true));
    one.await.unwrap();
    two.await.unwrap();
}

async fn scheduled_latch() {
    let signal = Arc::new(Latch::new(1));
    let first = signal.clone();
    let second = signal.clone();
    let (a, one) = spawn_waiter(async move { first.wait().await });
    let (b, two) = spawn_waiter(async move { second.wait().await });
    a.await.unwrap();
    b.await.unwrap();
    signal.count_down();
    one.await.unwrap();
    two.await.unwrap();
}

fn listeners(
    first: impl Future<Output = ()>,
    second: impl Future<Output = ()>,
    notify: impl FnOnce(),
    cancel: bool,
) {
    let mut cx = Context::from_waker(Waker::noop());
    let mut first = pin!(first);
    let mut second = pin!(second);
    assert!(first.as_mut().poll(&mut cx).is_pending());
    assert!(second.as_mut().poll(&mut cx).is_pending());
    if cancel {
        notify();
        assert!(first.poll(&mut cx).is_ready());
        assert!(second.poll(&mut cx).is_ready());
    }
    // On normal completion, both pending cancellation listeners unregister here.
}

fn watch_signal() {
    let (sender, mut first) = watch::channel(false);
    let mut second = first.clone();
    listeners(
        async { first.changed().await.unwrap() },
        async { second.changed().await.unwrap() },
        || assert!(!sender.send_replace(true)),
        true,
    );
}

fn latch_signal() {
    let signal = Latch::new(1);
    listeners(signal.wait(), signal.wait(), || signal.count_down(), true);
}

fn finish(ack: impl Future<Output = ()>, cleanup: impl FnOnce(), cancel: bool) {
    let mut cx = Context::from_waker(Waker::noop());
    let mut ack = pin!(ack);
    if cancel {
        assert!(ack.as_mut().poll(&mut cx).is_pending());
    }
    cleanup();
    if cancel {
        assert!(ack.poll(&mut cx).is_ready());
    }
}

async fn requested(receiver: &mut watch::Receiver<bool>) {
    while !*receiver.borrow_and_update() {
        receiver.changed().await.unwrap();
    }
}

fn watch_request(cancel: bool) {
    let (sender, mut worker) = watch::channel(false);
    let mut observer = worker.clone();
    let (done, mut finished) = watch::channel(false);
    let active = Arc::new(AtomicBool::new(false));
    let registry = black_box(active.clone());
    let dispatch = active.clone();
    assert!(!*worker.borrow());
    dispatch.store(true, Ordering::SeqCst);
    listeners(
        requested(&mut worker),
        requested(&mut observer),
        || {
            sender.send_replace(true);
            assert!(registry.load(Ordering::SeqCst));
        },
        cancel,
    );
    finish(
        requested(&mut finished),
        || {
            active.store(false, Ordering::SeqCst);
            done.send_replace(true);
        },
        cancel,
    );
}

fn latch_request(cancel: bool) {
    let record = Arc::new((AtomicU8::new(0), Latch::new(1), Latch::new(1)));
    let registry = black_box(record.clone());
    let observer = record.clone();
    let claim = |state: &AtomicU8, next| {
        state.compare_exchange(0, next, Ordering::AcqRel, Ordering::Acquire)
    };
    assert!(claim(&record.0, 1).is_ok() && record.1.try_wait().is_err());
    listeners(
        record.1.wait(),
        observer.1.wait(),
        || {
            registry.1.count_down();
            assert_eq!(claim(&registry.0, 2), Err(1));
        },
        cancel,
    );
    finish(registry.2.wait(), || record.2.count_down(), cancel);
}
