//! Several requests at once, with or without tokio.

use std::future::{poll_fn, Future};
use std::pin::Pin;
use std::task::Poll;

#[cfg(feature = "reqwest")]
use tokio::runtime::{Handle, RuntimeFlavor};
#[cfg(feature = "reqwest")]
use tokio::task::JoinSet;

use crate::core::client;

/// Runs at most `limit` futures at once. Results keep the input order. The first `Err` drops
/// the rest.
///
/// On a multi-thread tokio runtime each future is its own task, so replies are decoded on
/// several threads. Elsewhere, also without any runtime, the caller's thread polls them all.
pub(crate) async fn try_join_bounded<T, E, F>(
    limit: usize,
    futures: impl IntoIterator<Item = F>,
) -> Result<Vec<T>, E>
where
    F: Future<Output = Result<T, E>> + Send + 'static,
    T: Send + 'static,
    E: From<client::Error> + Send + 'static,
{
    let futures: Vec<F> = futures.into_iter().collect();
    let limit = limit.max(1);
    #[cfg(feature = "reqwest")]
    if Handle::try_current()
        .is_ok_and(|handle| handle.runtime_flavor() == RuntimeFlavor::MultiThread)
    {
        return join_spawned(limit, futures).await;
    }
    join_local(limit, futures).await
}

#[cfg(feature = "reqwest")]
async fn join_spawned<T, E, F>(limit: usize, futures: Vec<F>) -> Result<Vec<T>, E>
where
    F: Future<Output = Result<T, E>> + Send + 'static,
    T: Send + 'static,
    E: From<client::Error> + Send + 'static,
{
    let mut results: Vec<Option<T>> = futures.iter().map(|_| None).collect();
    let mut waiting = futures.into_iter().enumerate();
    // Dropping the set aborts its tasks.
    let mut running = JoinSet::new();
    loop {
        while running.len() < limit {
            let Some((index, future)) = waiting.next() else {
                break;
            };
            running.spawn(async move { (index, future.await) });
        }
        let Some(joined) = running.join_next().await else {
            break;
        };
        let (index, result) = joined.map_err(|err| {
            client::Error::ParseError(format!("a parallel request task failed: {err}"))
        })?;
        results[index] = Some(result?);
    }
    Ok(results.into_iter().flatten().collect())
}

async fn join_local<T, E, F>(limit: usize, futures: Vec<F>) -> Result<Vec<T>, E>
where
    F: Future<Output = Result<T, E>>,
{
    let mut results: Vec<Option<T>> = futures.iter().map(|_| None).collect();
    let mut waiting = futures.into_iter().enumerate();
    let mut running: Vec<(usize, Pin<Box<F>>)> = Vec::new();
    loop {
        while running.len() < limit {
            let Some((index, future)) = waiting.next() else {
                break;
            };
            running.push((index, Box::pin(future)));
        }
        if running.is_empty() {
            break;
        }
        let (position, result) = poll_fn(|cx| {
            for (position, (_, future)) in running.iter_mut().enumerate() {
                if let Poll::Ready(result) = future.as_mut().poll(cx) {
                    return Poll::Ready((position, result));
                }
            }
            Poll::Pending
        })
        .await;
        let (index, _) = running.remove(position);
        results[index] = Some(result?);
    }
    Ok(results.into_iter().flatten().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::sync::Arc;
    use std::task::{Context, Waker};
    use tokio::sync::Notify;

    type Outcome = Result<Vec<usize>, client::Error>;

    /// Runs the same test on several threads, on one thread, and without a runtime.
    fn everywhere<F: Future<Output = ()>>(test: impl Fn() -> F) {
        let multi = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .build();
        multi.unwrap().block_on(test());
        let single = tokio::runtime::Builder::new_current_thread().build();
        single.unwrap().block_on(test());

        let mut future = std::pin::pin!(test());
        let mut cx = Context::from_waker(Waker::noop());
        for _ in 0..10_000 {
            if future.as_mut().poll(&mut cx).is_ready() {
                return;
            }
        }
        panic!("the future hangs");
    }

    /// Suspends `n` times. Works without a runtime.
    async fn pause(mut n: usize) {
        poll_fn(|cx| {
            if n == 0 {
                return Poll::Ready(());
            }
            n -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        })
        .await
    }

    #[test]
    fn keeps_the_order_and_the_limit() {
        everywhere(|| async {
            let running = Arc::new(AtomicUsize::new(0));
            let most = Arc::new(AtomicUsize::new(0));
            let jobs = (0..20).map(|i| {
                let (running, most) = (running.clone(), most.clone());
                async move {
                    most.fetch_max(running.fetch_add(1, SeqCst) + 1, SeqCst);
                    pause(20 - i).await;
                    running.fetch_sub(1, SeqCst);
                    Ok(i)
                }
            });
            let out: Outcome = try_join_bounded(3, jobs).await;
            assert_eq!(out.unwrap(), (0..20).collect::<Vec<_>>());
            assert!((1..=3).contains(&most.load(SeqCst)));
        });
    }

    #[test]
    fn runs_side_by_side() {
        everywhere(|| async {
            // The first job can only end after the second has run.
            let gate = Arc::new(Notify::new());
            let jobs = [0, 1].map(|i| {
                let gate = gate.clone();
                async move {
                    if i == 0 {
                        gate.notified().await;
                    } else {
                        gate.notify_one();
                    }
                    Ok(i)
                }
            });
            let out: Outcome = try_join_bounded(2, jobs).await;
            assert_eq!(out.unwrap(), [0, 1]);
        });
    }

    #[test]
    fn first_error_stops_the_rest() {
        everywhere(|| async {
            let started = Arc::new(AtomicUsize::new(0));
            let jobs = (0..10).map(|i| {
                let started = started.clone();
                async move {
                    started.fetch_add(1, SeqCst);
                    if i == 1 {
                        return Err(client::Error::MissingOrInvalidSessionKey);
                    }
                    std::future::pending::<()>().await;
                    Ok(i)
                }
            });
            let out: Outcome = try_join_bounded(2, jobs).await;
            assert!(matches!(
                out,
                Err(client::Error::MissingOrInvalidSessionKey)
            ));
            assert!(started.load(SeqCst) <= 2);
        });
    }

    #[test]
    fn nothing_to_do_and_limit_zero() {
        everywhere(|| async {
            let none: Outcome = try_join_bounded(4, Vec::<std::future::Ready<_>>::new()).await;
            assert!(none.unwrap().is_empty());
            let one: Outcome = try_join_bounded(0, [std::future::ready(Ok(7))]).await;
            assert_eq!(one.unwrap(), [7]);
        });
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn a_panic_in_a_task_is_an_error() {
        let runtime = tokio::runtime::Builder::new_multi_thread().build().unwrap();
        let out: Outcome = runtime.block_on(try_join_bounded(
            1,
            [async { panic!("expected by this test") }],
        ));
        assert!(matches!(out, Err(client::Error::ParseError(_))));
    }
}
