use std::path::PathBuf;

use serde::Serialize;

/// Identifies one specific process instance.
///
/// Windows reuses process ids, so a pid alone may refer to a different program
/// by the time it is acted upon. The pid and creation time together do not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessIdentity {
    /// Process id.
    pub pid: u32,
    /// Creation time in 100 ns units since 1601-01-01 UTC (`FILETIME`).
    pub created_at: u64,
}

/// A row of the cheap system-wide process list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessEntry {
    /// Process id.
    pub pid: u32,
    /// Id of the process that created this one. It may no longer exist.
    pub parent_pid: u32,
    /// Executable file name, without its directory.
    pub name: String,
}

/// Details that require opening a handle to the process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessDetails {
    /// Stable identity.
    pub identity: ProcessIdentity,
    /// Full path of the executable.
    pub path: PathBuf,
}
