use log::info;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use thousands::Separable;

/// Performance tracking for realtime processing speed using atomics
pub struct PerformanceTracker {
    start_time: Instant,
    last_report: Mutex<Instant>,
    total_events: AtomicU64,
    events_since_last_report: AtomicU64,
    report_interval: Duration,
}

impl PerformanceTracker {
    pub fn new(report_interval: Duration) -> Self {
        let now = Instant::now();
        Self {
            start_time: now,
            last_report: Mutex::new(now),
            total_events: AtomicU64::new(0),
            events_since_last_report: AtomicU64::new(0),
            report_interval,
        }
    }

    pub fn record_event(&self) {
        self.total_events.fetch_add(1, Ordering::Relaxed);
        self.events_since_last_report
            .fetch_add(1, Ordering::Relaxed);
    }

    pub fn should_report(&self) -> bool {
        let last = self.last_report.lock().unwrap();
        last.elapsed() >= self.report_interval
    }

    pub fn report(&self) {
        let mut last = self.last_report.lock().unwrap();
        let elapsed = last.elapsed();
        let total_elapsed = self.start_time.elapsed();

        let events_interval = self.events_since_last_report.swap(0, Ordering::Relaxed);
        let total = self.total_events.load(Ordering::Relaxed);

        let current_rate = events_interval as f64 / elapsed.as_secs_f64();
        let overall_rate = total as f64 / total_elapsed.as_secs_f64();

        info!(
            "Processed: {} events | Current: {:.2} events/sec | Average: {:.2} events/sec | Total time: {:.1}s",
            total.separate_with_commas(),
            current_rate,
            overall_rate,
            total_elapsed.as_secs_f64()
        );

        *last = Instant::now();
    }

    pub fn final_report(&self) {
        let total_elapsed = self.start_time.elapsed();
        let total = self.total_events.load(Ordering::Relaxed);
        let overall_rate = total as f64 / total_elapsed.as_secs_f64();

        info!("=== Final Statistics ===");
        info!("Total events processed: {}", total);
        info!("Total time: {:.2}s", total_elapsed.as_secs_f64());
        info!("Average rate: {:.2} events/sec", overall_rate);
    }
}
