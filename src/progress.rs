use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

#[derive(Clone)]
pub struct ProgressReporter {
    _multi: Option<Arc<MultiProgress>>,
    overall_bar: Option<ProgressBar>,
    bytes_bar: Option<ProgressBar>,
    processed_bytes: Arc<AtomicU64>,
    total_bytes: u64,
    start_time: Instant,
}

impl ProgressReporter {
    pub fn new_cli(total_items: u64, total_bytes: u64, operation_name: &str) -> Self {
        let multi = Arc::new(MultiProgress::new());

        let overall_style = ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} items ({percent}%) [ETA: {eta}] | {msg}")
            .expect("Valid template")
            .progress_chars("=>-");

        let overall_bar = multi.add(ProgressBar::new(total_items));
        overall_bar.set_style(overall_style);
        overall_bar.set_message(operation_name.to_string());

        let bytes_bar = if total_bytes > 0 {
            let bytes_style = ProgressStyle::default_bar()
                .template("[{elapsed_precise}] [{bar:40.green/black}] {bytes}/{total_bytes} ({bytes_per_sec})")
                .expect("Valid template")
                .progress_chars("#>-");
            let bar = multi.add(ProgressBar::new(total_bytes));
            bar.set_style(bytes_style);
            Some(bar)
        } else {
            None
        };

        Self {
            _multi: Some(multi),
            overall_bar: Some(overall_bar),
            bytes_bar,
            processed_bytes: Arc::new(AtomicU64::new(0)),
            total_bytes,
            start_time: Instant::now(),
        }
    }

    pub fn new_silent(total_bytes: u64) -> Self {
        Self {
            _multi: None,
            overall_bar: None,
            bytes_bar: None,
            processed_bytes: Arc::new(AtomicU64::new(0)),
            total_bytes,
            start_time: Instant::now(),
        }
    }

    pub fn inc_item(&self, name: &str) {
        if let Some(bar) = &self.overall_bar {
            bar.inc(1);
            bar.set_message(name.to_string());
        }
    }

    pub fn inc_bytes(&self, bytes: u64) {
        self.processed_bytes.fetch_add(bytes, Ordering::Relaxed);
        if let Some(bar) = &self.bytes_bar {
            bar.inc(bytes);
        }
    }

    pub fn finish(&self, final_message: &str) {
        if let Some(bar) = &self.overall_bar {
            bar.finish_with_message(final_message.to_string());
        }
        if let Some(bar) = &self.bytes_bar {
            bar.finish();
        }
    }

    pub fn current_stats(&self) -> (u64, u64, f64, u64) {
        let bytes = self.processed_bytes.load(Ordering::Relaxed);
        let elapsed = self.start_time.elapsed().as_secs_f64();
        let speed = if elapsed > 0.0 {
            bytes as f64 / elapsed
        } else {
            0.0
        };
        let eta = if speed > 0.0 && self.total_bytes > bytes {
            ((self.total_bytes - bytes) as f64 / speed) as u64
        } else {
            0
        };
        (bytes, self.total_bytes, speed, eta)
    }
}
