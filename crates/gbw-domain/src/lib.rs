//! Platform-independent types and rules.
//!
//! Nothing in this crate talks to Windows, so everything here can be unit
//! tested with plain values.

mod process;
mod reading;
mod report;
mod timing;

pub use process::{ProcessDetails, ProcessEntry, ProcessIdentity};
pub use reading::Reading;
pub use report::{GpuAdapter, MemoryStatus, PowerScheme, SystemReport};
pub use timing::TimingSummary;
