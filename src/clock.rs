// The daemon's own time, by which everything it does later is due. It is the
// machine's, but for a test (PH_NOW_FILE is set), which may send it ahead with the
// request `advance`: a rest after a minute is then checked at once.
use std::ops::{Add, Sub};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{self, Duration};

/// How far ahead of the machine's, in microseconds.
static AHEAD: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Instant(time::Instant);

impl Instant {
    pub fn now() -> Self {
        Instant(time::Instant::now() + Duration::from_micros(AHEAD.load(Relaxed)))
    }

    pub fn elapsed(self) -> Duration {
        Self::now().saturating_duration_since(self)
    }

    pub fn saturating_duration_since(self, t: Instant) -> Duration {
        self.0.saturating_duration_since(t.0)
    }
}

impl Add<Duration> for Instant {
    type Output = Instant;
    fn add(self, d: Duration) -> Instant {
        Instant(self.0 + d)
    }
}

impl Sub for Instant {
    type Output = Duration;
    fn sub(self, t: Instant) -> Duration {
        self.saturating_duration_since(t)
    }
}

/// The seconds of the calendar by that time, for what is kept in a file.
pub fn epoch() -> i64 {
    millis() / 1000
}

pub fn millis() -> i64 {
    let real = time::SystemTime::now().duration_since(time::UNIX_EPOCH).unwrap_or_default();
    (real + Duration::from_micros(AHEAD.load(Relaxed))).as_millis() as i64
}

/// The day of a time in seconds since 1970, in UTC: `2026-12-28`.
pub fn day(at: i64) -> String {
    let mut buf = [0u8; 16];
    // SAFETY: gmtime_r fills a tm we own, and strftime writes at most the size it is given.
    let n = unsafe {
        let (t, mut tm) = (at as libc::time_t, std::mem::zeroed());
        libc::gmtime_r(&t, &mut tm);
        libc::strftime(buf.as_mut_ptr().cast(), buf.len(), c"%Y-%m-%d".as_ptr(), &tm)
    };
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

/// By how many seconds that differs from the machine's. Two clocks read one after the other can differ by one more.
pub fn ahead() -> i64 {
    Duration::from_micros(AHEAD.load(Relaxed)).as_secs() as i64
}

/// So many milliseconds, for a program that looks again after a while, or in a test as many times fewer as PH_PACE says.
pub fn paced(ms: u64) -> Duration {
    Duration::from_millis(ms / std::env::var("PH_PACE").ok().and_then(|p| p.parse().ok()).unwrap_or(1).max(1))
}

pub fn skip(d: Duration) {
    AHEAD.fetch_add(d.as_micros() as u64, Relaxed);
}
