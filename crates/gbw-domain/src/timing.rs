use std::time::Duration;

/// Summary of repeated duration measurements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimingSummary {
    /// Median (nearest rank).
    pub median: Duration,
    /// 95th percentile (nearest rank).
    pub p95: Duration,
    /// Slowest sample.
    pub max: Duration,
}

impl TimingSummary {
    /// Summarizes `samples`, or returns `None` when there are none.
    pub fn from_samples(mut samples: Vec<Duration>) -> Option<Self> {
        samples.sort_unstable();
        let max = *samples.last()?;
        let nearest_rank = |percent: usize| {
            let rank = (samples.len() * percent).div_ceil(100).max(1);
            samples[rank - 1]
        };
        Some(Self {
            median: nearest_rank(50),
            p95: nearest_rank(95),
            max,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_samples_means_no_summary() {
        assert_eq!(TimingSummary::from_samples(vec![]), None);
    }

    #[test]
    fn uses_nearest_rank_on_unsorted_samples() {
        let samples = (1..=100).rev().map(Duration::from_millis).collect();
        let summary = TimingSummary::from_samples(samples).unwrap();
        assert_eq!(summary.median, Duration::from_millis(50));
        assert_eq!(summary.p95, Duration::from_millis(95));
        assert_eq!(summary.max, Duration::from_millis(100));
    }

    #[test]
    fn single_sample_is_every_percentile() {
        let one = Duration::from_micros(7);
        let summary = TimingSummary::from_samples(vec![one]).unwrap();
        assert_eq!((summary.median, summary.p95, summary.max), (one, one, one));
    }
}
