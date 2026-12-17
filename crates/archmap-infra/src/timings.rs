//! Where the time of one command goes, for `COEVON_TIMINGS=1`: the work marks where each phase starts, and the command
//! says how long each took when it is done. Work on another thread records its own time beside the phases. Without the
//! variable nothing is recorded.
use std::{
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

static ON: LazyLock<bool> =
    LazyLock::new(|| std::env::var_os("COEVON_TIMINGS").is_some_and(|v| v == "1"));

/// One phase and its time so far; `beside` for work done on another thread meanwhile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spent {
    pub phase: &'static str,
    pub took: Duration,
    pub beside: bool,
}

/// The phases in the order they first started, and the one running now.
#[derive(Default)]
struct Book {
    spent: Vec<Spent>,
    open: Option<(&'static str, Instant)>,
}

static BOOK: Mutex<Book> = Mutex::new(Book {
    spent: Vec::new(),
    open: None,
});

impl Book {
    fn add(&mut self, phase: &'static str, took: Duration, beside: bool) {
        match self
            .spent
            .iter_mut()
            .find(|s| s.phase == phase && s.beside == beside)
        {
            Some(spent) => spent.took += took,
            None => self.spent.push(Spent {
                phase,
                took,
                beside,
            }),
        }
    }

    fn close(&mut self, now: Instant) {
        if let Some((phase, since)) = self.open.take() {
            self.add(phase, now.saturating_duration_since(since), false);
        }
    }
}

fn book() -> std::sync::MutexGuard<'static, Book> {
    BOOK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether timings are being recorded.
pub fn enabled() -> bool {
    *ON
}

/// The phase that starts now; the one before it ends here. A phase that comes again adds to its time.
pub fn mark(phase: &'static str) {
    if enabled() {
        let now = Instant::now();
        let mut book = book();
        book.close(now);
        book.open = Some((phase, now));
    }
}

/// Time spent on `phase` on another thread, beside the phases.
pub fn record(phase: &'static str, took: Duration) {
    if enabled() {
        book().add(phase, took, true);
    }
}

/// Each phase and the time it took, in the order they first started (the running one ends now).
pub fn taken() -> Vec<Spent> {
    if !enabled() {
        return Vec::new();
    }
    let mut book = book();
    book.close(Instant::now());
    book.spent.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phase_ends_where_the_next_starts_and_adds_up_when_it_comes_again() {
        let start = Instant::now();
        let ms = Duration::from_millis;
        let mut book = Book {
            open: Some(("index", start)),
            ..Book::default()
        };
        book.close(start + ms(30));
        book.open = Some(("draft", start + ms(30)));
        book.add("open", ms(7), true);
        book.close(start + ms(40));
        book.open = Some(("index", start + ms(40)));
        book.close(start + ms(45));
        book.close(start + ms(99));
        let spent = |phase, took, beside| Spent {
            phase,
            took,
            beside,
        };
        assert_eq!(
            book.spent,
            [
                spent("index", ms(35), false),
                spent("open", ms(7), true),
                spent("draft", ms(10), false),
            ]
        );
    }
}
