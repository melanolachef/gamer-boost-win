use gbw_domain::SystemReport;
use gbw_platform::{gpu, memory, power, process};

/// Collects a read-only report. A failing source does not affect the others.
pub fn system_report() -> SystemReport {
    SystemReport {
        memory: memory::status().into(),
        gpus: gpu::adapters().into(),
        power_scheme: power::active_scheme().into(),
        process_count: process::list().map(|entries| entries.len()).into(),
    }
}
