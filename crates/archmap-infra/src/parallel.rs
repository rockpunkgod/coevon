//! Work on many files at once: reading and hashing a project's files, parsing its code. A large project has thousands
//! of files and a thread per core reads them several times faster than one does. Results come back in the order of the
//! items, so whatever is built from them is the same as with one thread.
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};

/// At most this many threads, so a project being read leaves the rest of the computer usable.
const MOST_THREADS: usize = 8;
/// `work` on every item, on several threads, the results in the order of the items.
pub fn map<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    batched::<16, _, _>(items, work)
}

/// AST scans reserve the byte budget in groups of at most 32 or 64 files.
/// Give workers one file at a time so one large source doesn't stall a batch.
pub(crate) fn parse<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    batched::<1, _, _>(items, work)
}

fn batched<const BATCH: usize, T: Sync, R: Send>(
    items: &[T],
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let threads = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(MOST_THREADS)
        .min(items.len().div_ceil(BATCH));
    if threads <= 1 {
        return items.iter().map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Vec<R>)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let start = next.fetch_add(BATCH, Ordering::Relaxed);
                if start >= items.len() {
                    break;
                }
                let end = (start + BATCH).min(items.len());
                let results = items[start..end].iter().map(&work).collect();
                done.lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push((start, results));
            });
        }
    });
    let mut done = done.into_inner().unwrap_or_else(|e| e.into_inner());
    done.sort_unstable_by_key(|(start, _)| *start);
    done.into_iter().flat_map(|(_, results)| results).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn results_come_back_in_the_order_of_the_items() {
        let items: Vec<u32> = (0..1000).collect();
        let doubled = super::map(&items, |n| {
            // Some items take longer, so batches finish out of order.
            if n % 97 == 0 {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            n * 2
        });
        assert_eq!(doubled, items.iter().map(|n| n * 2).collect::<Vec<_>>());
        assert_eq!(super::map(&[] as &[u32], |n| *n), Vec::<u32>::new());
        assert_eq!(super::map(&[7], |n| n + 1), [8]);
        assert_eq!(super::parse(&items[..32], |n| n * 2), doubled[..32]);
    }
}
