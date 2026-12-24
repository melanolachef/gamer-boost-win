//! UI-independent application core.
//!
//! Every front end (desktop application and CLI) goes through this crate.

mod report;
mod scan;

pub use report::system_report;
pub use scan::{ScanTimings, measure_process_scan};
