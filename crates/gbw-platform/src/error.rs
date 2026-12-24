/// Failure of a Windows API call.
#[derive(Debug, thiserror::Error)]
#[error("{operation} failed: {source}")]
pub struct Error {
    operation: &'static str,
    source: windows::core::Error,
}

/// Result of a Windows API call.
pub type Result<T> = std::result::Result<T, Error>;

/// Attaches the name of the failing API to an error.
pub(crate) trait Context<T> {
    fn context(self, operation: &'static str) -> Result<T>;
}

impl<T> Context<T> for windows::core::Result<T> {
    fn context(self, operation: &'static str) -> Result<T> {
        self.map_err(|source| Error { operation, source })
    }
}
