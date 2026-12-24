use serde::Serialize;

use crate::Reading;

/// Physical memory and commit charge, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct MemoryStatus {
    /// Physical memory usable by Windows.
    #[cfg_attr(test, ts(type = "number"))]
    pub total: u64,
    /// Physical memory that can be handed out without paging.
    #[cfg_attr(test, ts(type = "number"))]
    pub available: u64,
    /// Memory committed by all processes and the kernel.
    #[cfg_attr(test, ts(type = "number"))]
    pub committed: u64,
    /// Maximum commit without growing the page file.
    #[cfg_attr(test, ts(type = "number"))]
    pub commit_limit: u64,
}

/// A display adapter known to the Windows graphics kernel.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct GpuAdapter {
    /// Name reported by the driver.
    pub name: Reading<String>,
    /// Temperature in degrees Celsius.
    pub temperature_celsius: Reading<f32>,
}

/// A Windows power scheme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PowerScheme {
    /// Scheme GUID, lowercase and hyphenated.
    pub id: String,
    /// Localized name.
    pub name: String,
}

/// Point-in-time, read-only view of the system.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct SystemReport {
    /// Memory state.
    pub memory: Reading<MemoryStatus>,
    /// Display adapters.
    pub gpus: Reading<Vec<GpuAdapter>>,
    /// Active power scheme.
    pub power_scheme: Reading<PowerScheme>,
    /// Number of running processes.
    #[cfg_attr(test, ts(as = "Reading<u32>"))]
    pub process_count: Reading<usize>,
}
