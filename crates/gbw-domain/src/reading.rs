use serde::Serialize;

/// A measurement that may legitimately be impossible to collect.
///
/// The application must never invent a metric. A value that cannot be read is
/// carried as [`Reading::Unavailable`], with a reason the UI can display,
/// instead of a zero that looks like real data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum Reading<T> {
    /// The value was measured.
    Available {
        /// The measured value.
        value: T,
    },
    /// The value could not be measured.
    Unavailable {
        /// Human-readable explanation.
        reason: String,
    },
}

impl<T> Reading<T> {
    /// Wraps a measured value.
    pub fn available(value: T) -> Self {
        Self::Available { value }
    }

    /// Records why a value is missing.
    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self::Unavailable {
            reason: reason.into(),
        }
    }

    /// Returns the value, if it was measured.
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Available { value } => Some(value),
            Self::Unavailable { .. } => None,
        }
    }
}

impl<T, E: std::fmt::Display> From<Result<T, E>> for Reading<T> {
    fn from(result: Result<T, E>) -> Self {
        match result {
            Ok(value) => Self::available(value),
            Err(error) => Self::unavailable(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_result_keeps_its_reason_and_has_no_value() {
        let reading: Reading<u32> = Err::<u32, _>("access denied").into();
        assert_eq!(reading, Reading::unavailable("access denied"));
        assert_eq!(reading.value(), None);
    }

    #[test]
    fn successful_result_exposes_its_value() {
        let reading: Reading<u32> = Ok::<_, String>(42).into();
        assert_eq!(reading.value(), Some(&42));
    }
}
