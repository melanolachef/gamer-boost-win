use std::time::Instant;

use gbw_domain::TimingSummary;
use gbw_platform::{Result, process};

/// Cost of the two ways of scanning processes.
#[derive(Debug, Clone, Copy)]
pub struct ScanTimings {
    /// Processes seen in the last iteration.
    pub processes: usize,
    /// How many of them could be opened in the last iteration.
    pub inspected: usize,
    /// Listing names only.
    pub list: TimingSummary,
    /// Listing, then opening every process.
    pub list_and_inspect: TimingSummary,
}

/// Measures the cost of a process scan, or returns `None` for zero iterations.
pub fn measure_process_scan(iterations: u32) -> Result<Option<ScanTimings>> {
    let (mut list_samples, mut full_samples) = (Vec::new(), Vec::new());
    let (mut processes, mut inspected) = (0, 0);
    for _ in 0..iterations {
        let start = Instant::now();
        let entries = process::list()?;
        list_samples.push(start.elapsed());
        inspected = entries
            .iter()
            .filter(|entry| process::inspect(entry.pid).is_ok())
            .count();
        full_samples.push(start.elapsed());
        processes = entries.len();
    }
    Ok(TimingSummary::from_samples(list_samples)
        .zip(TimingSummary::from_samples(full_samples))
        .map(|(list, list_and_inspect)| ScanTimings {
            processes,
            inspected,
            list,
            list_and_inspect,
        }))
}
