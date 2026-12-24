//! Summary of measured times.

/// Median, 95th percentile and maximum of a list of times in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Summary {
    pub(crate) count: usize,
    pub(crate) median: f64,
    pub(crate) p95: f64,
    pub(crate) max: f64,
}

impl Summary {
    /// Returns `None` for an empty list.
    pub(crate) fn of(times: &[f64]) -> Option<Self> {
        let mut sorted = times.to_vec();
        sorted.sort_by(f64::total_cmp);
        let max = *sorted.last()?;
        // Nearest rank: the smallest value that at least `share` percent of the values do not exceed.
        let rank = |share: usize| sorted[(sorted.len() * share).div_ceil(100).max(1) - 1];
        Some(Self {
            count: sorted.len(),
            median: rank(50),
            p95: rank(95),
            max,
        })
    }

    pub(crate) fn line(&self) -> String {
        format!(
            "median {:.2} ms, p95 {:.2} ms, max {:.2} ms (n={})",
            self.median, self.p95, self.max, self.count
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Summary;

    #[test]
    fn summary_of_nothing_is_none() {
        assert_eq!(Summary::of(&[]), None);
    }

    #[test]
    fn summary_uses_nearest_rank() {
        let times: Vec<f64> = (1..=100).rev().map(f64::from).collect();
        let summary = Summary::of(&times).unwrap();
        assert_eq!(
            (summary.count, summary.median, summary.p95, summary.max),
            (100, 50.0, 95.0, 100.0)
        );
    }

    #[test]
    fn summary_of_one_value_repeats_it() {
        let summary = Summary::of(&[3.5]).unwrap();
        assert_eq!((summary.median, summary.p95, summary.max), (3.5, 3.5, 3.5));
    }
}
