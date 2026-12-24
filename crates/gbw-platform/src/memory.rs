//! System memory state.

use gbw_domain::MemoryStatus;
use windows::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};

use crate::{Result, error::Context};

/// Reads physical memory and commit charge.
pub fn status() -> Result<MemoryStatus> {
    let size = size_of::<PERFORMANCE_INFORMATION>() as u32;
    let mut info = PERFORMANCE_INFORMATION {
        cb: size,
        ..Default::default()
    };
    // SAFETY: `info` is a valid, writable structure and `size` is its size.
    unsafe { GetPerformanceInfo(&mut info, size) }.context("GetPerformanceInfo")?;

    // Every counter except the page size itself is expressed in pages.
    let bytes = |pages: usize| pages as u64 * info.PageSize as u64;
    Ok(MemoryStatus {
        total: bytes(info.PhysicalTotal),
        available: bytes(info.PhysicalAvailable),
        committed: bytes(info.CommitTotal),
        commit_limit: bytes(info.CommitLimit),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn reports_consistent_values() {
        let status = super::status().unwrap();
        assert!(status.total > 0);
        assert!(status.available <= status.total);
        assert!(status.committed <= status.commit_limit);
    }
}
