//! Terminal progress bars for batch operations.

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

pub struct ProgressReporter {
    _multi: MultiProgress,
    overall_bar: ProgressBar,
    bytes_bar: Option<ProgressBar>,
}

impl ProgressReporter {
    pub fn new_cli(total_items: u64, total_bytes: u64, operation_name: &str) -> Self {
        let multi = MultiProgress::new();

        let overall_bar = multi.add(ProgressBar::new(total_items));
        overall_bar.set_style(bar_style(
            "[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} items ({percent}%) [ETA: {eta}] | {msg}",
            "=>-",
        ));
        overall_bar.set_message(operation_name.to_string());

        let bytes_bar = (total_bytes > 0).then(|| {
            let bar = multi.add(ProgressBar::new(total_bytes));
            bar.set_style(bar_style(
                "[{elapsed_precise}] [{bar:40.green/black}] {bytes}/{total_bytes} ({bytes_per_sec})",
                "#>-",
            ));
            bar
        });

        Self {
            _multi: multi,
            overall_bar,
            bytes_bar,
        }
    }

    pub fn inc_item(&self, name: &str) {
        self.overall_bar.inc(1);
        self.overall_bar.set_message(name.to_string());
    }

    pub fn inc_bytes(&self, bytes: u64) {
        if let Some(bar) = &self.bytes_bar {
            bar.inc(bytes);
        }
    }

    pub fn finish(&self, final_message: &str) {
        self.overall_bar.finish_with_message(final_message.to_string());
        if let Some(bar) = &self.bytes_bar {
            bar.finish();
        }
    }
}

fn bar_style(template: &str, progress_chars: &str) -> ProgressStyle {
    // fall back to the default bar if the template is invalid
    ProgressStyle::default_bar()
        .template(template)
        .unwrap_or_else(|_| ProgressStyle::default_bar())
        .progress_chars(progress_chars)
}
