//! Process-wide `SIGINT`/`SIGTERM` coordination for streamed `xtask` checks.
//!
//! Installing a Tokio Unix signal listener replaces the process signal disposition for the
//! remainder of the process lifetime. Running one permanent signal listener thread keeps
//! interruption active across both streamed commands (routed into the active runner so it
//! can kill the child and flush partial diagnostics) and subsequent synchronous checks
//! (exiting immediately with `128 + signal` when no streamed command is active).

#[cfg(unix)]
use std::sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicU64, Ordering},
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
        let worker_active = Arc::clone(&active);
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<()>(1);

        let _ = std::thread::Builder::new()
            .name("xtask-signals".to_owned())
            .spawn(move || {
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

                    loop {
                        let sig = match (sigint.as_mut(), sigterm.as_mut()) {
                            (Some(int), Some(term)) => tokio::select! {
                                Some(()) = int.recv() => 2,
                                Some(()) = term.recv() => 15,
                                else => break,
                            },
                            (Some(int), None) => match int.recv().await {
                                Some(()) => 2,
                                None => break,
                            },
                            (None, Some(term)) => match term.recv().await {
                                Some(()) => 15,
                                None => break,
                            },
                            (None, None) => break,
                        };

                        let waiter = worker_active.lock().ok().and_then(|mut slot| slot.take());
                        if let Some((_, tx)) = waiter {
                            let _ = tx.send(sig);
                        } else {
                            std::process::exit(128_i32.saturating_add(sig));
                        }
                    }
                });
            });

        let _ = ready_rx.recv();
        Self {
            active,
            next_token: AtomicU64::new(1),
        }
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
