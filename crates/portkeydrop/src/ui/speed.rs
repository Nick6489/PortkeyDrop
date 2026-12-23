//! Combined payload throughput sampled on the UI timer.
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Speed {
    last: Option<(Instant, u64)>,
    previous: Option<(Instant, u64)>,
    pub bytes_per_second: u64,
}

impl Speed {
    /// Smooth over two half-second intervals. Use real elapsed time because
    /// modal windows and busy event loops can delay timer delivery.
    pub fn update(&mut self, now: Instant, bytes: u64) -> bool {
        let Some(last) = self.last else {
            self.last = Some((now, bytes));
            return false;
        };
        if now.duration_since(last.0) < Duration::from_millis(500) {
            return false;
        }
        let (start, base) = self.previous.replace(last).unwrap_or(last);
        self.last = Some((now, bytes));
        let rate = (bytes.saturating_sub(base) as f64 / now.duration_since(start).as_secs_f64())
            .round() as u64;
        let changed = rate != self.bytes_per_second;
        self.bytes_per_second = rate;
        changed
    }

    pub fn label(&self) -> String {
        format!(
            "Speed: {}/s",
            portkeydrop_core::transfer::format_bytes(self.bytes_per_second)
        )
    }
}

#[test]
fn samples_elapsed_time_and_returns_to_idle() {
    let start = Instant::now();
    let mut speed = Speed::default();
    assert!(!speed.update(start, 100));
    assert!(!speed.update(start + Duration::from_millis(100), 200));
    assert!(speed.update(start + Duration::from_millis(500), 600));
    assert_eq!(speed.bytes_per_second, 1000);
    assert!(speed.update(start + Duration::from_secs(2), 1100));
    assert_eq!(speed.bytes_per_second, 500);
    speed.update(start + Duration::from_secs(3), 1100);
    speed.update(start + Duration::from_secs(4), 1100);
    assert_eq!(speed.label(), "Speed: 0 B/s");
}
