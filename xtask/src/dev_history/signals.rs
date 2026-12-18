//! Process-wide `SIGINT`/`SIGTERM` coordination for `xtask` development-history sessions.
//!
//! Installing a Tokio Unix signal listener replaces the process signal disposition for the
//! remainder of the process lifetime. One permanent signal listener thread records the first
//! observed signal in a session-scoped sticky atomic and wakes any active streamed command,
//! absorbing repeated signals during pipe draining and receipt finalization so partial
//! diagnostics and terminal `end` records flush cleanly before `main()` exits `128 + signal`.

#[cfg(unix)]
use std::sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicI32, AtomicU64, Ordering},
};
#[cfg(unix)]
use tokio::sync::oneshot;

/// Guard that routes `SIGINT`/`SIGTERM` to the active streamed check while alive.
pub(super) struct InterruptGuard {
    #[cfg(unix)]
    token: u64,
    #[cfg(unix)]
    rx: Option<oneshot::Receiver<i32>>,
}

/// Installs the signal listener thread (if not already running) and clears any prior
/// session's pending signal before `receipt.head` is written.
pub(super) fn install_session_signal_handler() {
    #[cfg(unix)]
    SignalHub::global().reset_pending();
}

/// Returns the first `SIGINT` (`2`) or `SIGTERM` (`15`) received during the current session.
pub(super) fn pending_signal() -> Option<i32> {
    #[cfg(unix)]
    {
        SignalHub::global().pending()
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// Arms process interruption routing for the duration of one streamed command.
pub(super) fn arm_interrupt_guard() -> InterruptGuard {
    #[cfg(unix)]
    {
        let hub = SignalHub::global();
        let (token, rx) = hub.arm();
        InterruptGuard {
            token,
            rx: Some(rx),
        }
    }
    #[cfg(not(unix))]
    {
        InterruptGuard {}
    }
}

impl InterruptGuard {
    /// Resolves with the Unix signal number (`2` for `SIGINT`, `15` for `SIGTERM`) when
    /// interrupted, or returns `None` if signal handling is unavailable.
    pub(super) async fn recv(&mut self) -> Option<i32> {
        #[cfg(unix)]
        {
            let rx = self.rx.take()?;
            rx.await.ok()
        }
        #[cfg(not(unix))]
        {
            tokio::signal::ctrl_c().await.ok().map(|()| 2)
        }
    }
}

#[cfg(unix)]
impl Drop for InterruptGuard {
    fn drop(&mut self) {
        SignalHub::global().disarm(self.token);
    }
}

#[cfg(unix)]
type ActiveWaiterSlot = Arc<Mutex<Option<(u64, oneshot::Sender<i32>)>>>;

#[cfg(unix)]
struct SignalHub {
    active: ActiveWaiterSlot,
    pending: Arc<AtomicI32>,
    next_token: AtomicU64,
}

#[cfg(unix)]
impl SignalHub {
    fn global() -> &'static Self {
        static HUB: OnceLock<SignalHub> = OnceLock::new();
        HUB.get_or_init(Self::start)
    }

    fn start() -> Self {
        let active: ActiveWaiterSlot = Arc::new(Mutex::new(None));
        let pending = Arc::new(AtomicI32::new(0));
        let worker_active = Arc::clone(&active);
        let worker_pending = Arc::clone(&pending);
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<()>(1);

        let _ = std::thread::Builder::new()
            .name("xtask-signals".to_owned())
            .spawn(move || {
                run_signal_loop(worker_active, worker_pending, ready_tx);
            });

        let _ = ready_rx.recv();
        Self {
            active,
            pending,
            next_token: AtomicU64::new(1),
        }
    }

    fn reset_pending(&self) {
        self.pending.store(0, Ordering::SeqCst);
    }

    fn pending(&self) -> Option<i32> {
        let sig = self.pending.load(Ordering::SeqCst);
        (sig != 0).then_some(sig)
    }

    fn arm(&self) -> (u64, oneshot::Receiver<i32>) {
        let token = self.next_token.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        if let Ok(mut slot) = self.active.lock() {
            *slot = Some((token, tx));
        }
        (token, rx)
    }

    fn disarm(&self, token: u64) {
        if let Ok(mut slot) = self.active.lock()
            && slot.as_ref().is_some_and(|(current, _)| *current == token)
        {
            *slot = None;
        }
    }
}

#[cfg(unix)]
fn run_signal_loop(
    worker_active: ActiveWaiterSlot,
    worker_pending: Arc<AtomicI32>,
    ready_tx: std::sync::mpsc::SyncSender<()>,
) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
    else {
        let _ = ready_tx.send(());
        return;
    };
    runtime.block_on(async move {
        use tokio::signal::unix::{SignalKind, signal};

        let mut sigint = signal(SignalKind::interrupt()).ok();
        let mut sigterm = signal(SignalKind::terminate()).ok();
        let _ = ready_tx.send(());

        while let Some(sig) = next_unix_signal(sigint.as_mut(), sigterm.as_mut()).await {
            let _ = worker_pending.compare_exchange(0, sig, Ordering::SeqCst, Ordering::SeqCst);
            let waiter = worker_active.lock().ok().and_then(|mut slot| slot.take());
            if let Some((_, tx)) = waiter {
                let _ = tx.send(sig);
            }
        }
    });
}

#[cfg(unix)]
async fn next_unix_signal(
    sigint: Option<&mut tokio::signal::unix::Signal>,
    sigterm: Option<&mut tokio::signal::unix::Signal>,
) -> Option<i32> {
    match (sigint, sigterm) {
        (Some(int), Some(term)) => tokio::select! {
            Some(()) = int.recv() => Some(2),
            Some(()) = term.recv() => Some(15),
            else => None,
        },
        (Some(int), None) => int.recv().await.map(|()| 2),
        (None, Some(term)) => term.recv().await.map(|()| 15),
        (None, None) => None,
    }
}
