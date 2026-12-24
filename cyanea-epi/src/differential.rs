//! Differential binding and accessibility analysis.
//!
//! Counts are normalized with the median of ratios method of DESeq2, then each
//! peak is tested with Welch's t-test.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use cyanea_stats::testing::t_test_two_sample;

use crate::error::Result;
use crate::EpiError;

/// Result of differential binding analysis for a region.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DiffResult {
    /// Region name/ID.
    pub region_id: String,
    /// Log2 fold change (group1 / group2).
    pub log2_fc: f64,
    /// Two-sided p-value of Welch's t-test.
    pub p_value: f64,
    /// Q-value (BH-corrected p-value).
    pub q_value: f64,
    /// Mean count in group 1.
    pub mean_count_1: f64,
    /// Mean count in group 2.
    pub mean_count_2: f64,
}

/// Perform differential peak analysis on normalized counts.
///
/// Input: count matrix (peaks x samples), conditions (group assignment for each sample).
/// Groups must be 0 or 1.
/// Uses size factor normalization (median of ratios) and Welch's t-test per peak.
/// This is not the negative binomial model of DESeq2. A group with a single
/// sample gives a p-value of 1.
pub fn differential_peaks(
    count_matrix: &[Vec<u32>],
    conditions: &[u8],
    region_ids: &[String],
    pseudocount: f64,
) -> Result<Vec<DiffResult>> {
    if count_matrix.is_empty() {
        return Err(EpiError::InsufficientData(
            "Count matrix is empty".to_string(),
        ));
    }

    let n_samples = count_matrix[0].len();
    if conditions.len() != n_samples {
        return Err(EpiError::InvalidInput(
            "Condition count must equal sample count".to_string(),
        ));
    }

    // Compute size factors (median of ratios)
    let size_factors = compute_size_factors(count_matrix)?;

    // Separate by condition
    let mut group1_indices = Vec::new();
    let mut group2_indices = Vec::new();

    for (i, &cond) in conditions.iter().enumerate() {
        match cond {
            0 => group1_indices.push(i),
            1 => group2_indices.push(i),
            _ => {
                return Err(EpiError::InvalidInput(
                    "Conditions must be 0 or 1".to_string(),
                ))
            }
        }
    }

    if group1_indices.is_empty() || group2_indices.is_empty() {
        return Err(EpiError::InsufficientData(
            "Both groups must have samples".to_string(),
        ));
    }

    // Test each region
    let mut results = Vec::new();

    for (region_idx, counts) in count_matrix.iter().enumerate() {
        let region_id = region_ids
            .get(region_idx)
            .cloned()
            .unwrap_or_else(|| format!("region_{}", region_idx));

        let g1_counts: Vec<f64> = group1_indices
            .iter()
            .map(|&i| (counts[i] as f64 + pseudocount) / size_factors[i])
            .collect();

        let g2_counts: Vec<f64> = group2_indices
            .iter()
            .map(|&i| (counts[i] as f64 + pseudocount) / size_factors[i])
            .collect();

        let mean1 = g1_counts.iter().sum::<f64>() / g1_counts.len().max(1) as f64;
        let mean2 = g2_counts.iter().sum::<f64>() / g2_counts.len().max(1) as f64;

        let log2_fc = (mean1 / mean2.max(1e-10)).log2();

        let p_value = welch_p_value(&g1_counts, &g2_counts);

        results.push(DiffResult {
            region_id,
            log2_fc,
            p_value,
            q_value: p_value, // Will be corrected later
            mean_count_1: mean1,
            mean_count_2: mean2,
        });
    }

    // Apply Benjamini-Hochberg correction
    apply_bh_correction(&mut results);

    Ok(results)
}

/// Compute size factors using median of ratios method.
fn compute_size_factors(count_matrix: &[Vec<u32>]) -> Result<Vec<f64>> {
    if count_matrix.is_empty() {
        return Err(EpiError::InsufficientData(
            "Count matrix is empty".to_string(),
        ));
    }

    let n_samples = count_matrix[0].len();
    let mut size_factors = vec![1.0; n_samples];

    // Compute geometric mean for each region
    let geometric_means: Vec<f64> = count_matrix
        .iter()
        .map(|counts| {
            let prod: f64 = counts.iter().map(|&c| (c as f64 + 1.0).ln()).sum();
            (prod / counts.len() as f64).exp()
        })
        .collect();

    // Compute ratios for each sample
    for sample_idx in 0..n_samples {
        let mut ratios = Vec::new();

        for (region_idx, counts) in count_matrix.iter().enumerate() {
            if geometric_means[region_idx] > 0.0 && counts[sample_idx] > 0 {
                ratios.push((counts[sample_idx] as f64) / geometric_means[region_idx]);
            }
        }

        if !ratios.is_empty() {
            ratios.sort_by(|a, b| a.partial_cmp(b).unwrap());
            size_factors[sample_idx] = ratios[ratios.len() / 2]; // Median
        }
    }

    Ok(size_factors)
}

/// Two-sided p-value of Welch's t-test (unequal variances).
///
/// Returns 1 when there is nothing to test: a group with fewer than two
/// samples, or no variance in either group.
fn welch_p_value(group1: &[f64], group2: &[f64]) -> f64 {
    match t_test_two_sample(group1, group2, false) {
        Ok(test) if !test.p_value.is_nan() => test.p_value,
        _ => 1.0,
    }
}

/// Apply Benjamini-Hochberg correction to p-values in-place.
fn apply_bh_correction(results: &mut [DiffResult]) {
    let n = results.len() as f64;

    // Sort by p-value
    results.sort_by(|a, b| a.p_value.partial_cmp(&b.p_value).unwrap());

    // Compute q-values
    for (i, result) in results.iter_mut().enumerate() {
        let rank = (i as f64) + 1.0;
        result.q_value = (result.p_value * n / rank).min(1.0);
    }

    // Ensure monotonicity
    for i in (1..results.len()).rev() {
        results[i - 1].q_value = results[i - 1].q_value.min(results[i].q_value);
    }
}

/// Count reads overlapping peaks for each sample.
pub fn count_reads_in_peaks(reads: &[(String, u64, u64)], peaks: &[(u64, u64)]) -> Vec<u32> {
    let mut counts = vec![0u32; peaks.len()];

    for (_chrom, read_start, read_end) in reads {
        for (peak_idx, (peak_start, peak_end)) in peaks.iter().enumerate() {
            // Check overlap
            if read_start < peak_end && read_end > peak_start {
                counts[peak_idx] = counts[peak_idx].saturating_add(1);
            }
        }
    }

    counts
}

/// Compute MA plot data (mean abundance vs log2 fold change).
pub fn ma_plot_data(diff_results: &[DiffResult]) -> Vec<(f64, f64)> {
    diff_results
        .iter()
        .map(|r| {
            let mean_log2 = (r.mean_count_1.log2() + r.mean_count_2.log2()) / 2.0;
            (mean_log2, r.log2_fc)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_differential_peaks() {
        let count_matrix = vec![
            vec![10, 20, 5, 15],
            vec![100, 110, 20, 25],
            vec![50, 45, 100, 95],
        ];

        let conditions = vec![0, 0, 1, 1];
        let region_ids = vec![
            "peak1".to_string(),
            "peak2".to_string(),
            "peak3".to_string(),
        ];

        let results = differential_peaks(&count_matrix, &conditions, &region_ids, 1.0).unwrap();

        assert_eq!(results.len(), 3);
        for result in &results {
            assert!(!result.log2_fc.is_nan());
            assert!(result.p_value >= 0.0 && result.p_value <= 1.0);
        }
    }

    #[test]
    fn p_value_matches_reference_value() {
        // t = -6.793662, df = 4.351931; the expected value comes from integrating
        // the Student t density numerically.
        let p = welch_p_value(&[10.0, 12.0, 11.0, 13.0], &[20.0, 22.0, 19.0, 25.0]);
        assert!((p - 0.001_796_718).abs() < 1e-6, "got {p}");
    }

    #[test]
    fn p_value_falls_as_the_difference_grows() {
        let base = [10.0, 12.0, 11.0];
        let p: Vec<f64> = [0.0, 2.0, 5.0, 20.0]
            .iter()
            .map(|shift| welch_p_value(&base, &base.map(|x| x + shift)))
            .collect();
        assert!((p[0] - 1.0).abs() < 1e-9);
        assert!(p.windows(2).all(|w| w[1] < w[0]), "got {p:?}");
    }

    #[test]
    fn p_value_is_one_without_replicates_or_variance() {
        assert_eq!(welch_p_value(&[10.0], &[50.0]), 1.0);
        assert_eq!(welch_p_value(&[10.0, 10.0], &[50.0, 50.0]), 1.0);
    }

    #[test]
    fn test_count_reads_in_peaks() {
        let reads = vec![
            ("chr1".to_string(), 100, 150),
            ("chr1".to_string(), 120, 170),
        ];

        let peaks = vec![(50, 200), (250, 300)];
        let counts = count_reads_in_peaks(&reads, &peaks);

        assert_eq!(counts[0], 2);
        assert_eq!(counts[1], 0);
    }

    #[test]
    fn test_ma_plot_data() {
        let results = vec![DiffResult {
            region_id: "peak1".to_string(),
            log2_fc: 2.0,
            p_value: 0.01,
            q_value: 0.05,
            mean_count_1: 100.0,
            mean_count_2: 25.0,
        }];

        let data = ma_plot_data(&results);
        assert_eq!(data.len(), 1);
        assert!(data[0].0 > 0.0);
    }

    #[test]
    fn test_size_factor_computation() {
        let count_matrix = vec![vec![10, 20], vec![100, 200], vec![1000, 2000]];

        let sf = compute_size_factors(&count_matrix).unwrap();
        assert_eq!(sf.len(), 2);
        assert!(sf[0] > 0.0);
        assert!(sf[1] > 0.0);
    }

    #[test]
    fn test_bh_correction() {
        let mut results = vec![
            DiffResult {
                region_id: "1".to_string(),
                log2_fc: 1.0,
                p_value: 0.001,
                q_value: 0.0,
                mean_count_1: 10.0,
                mean_count_2: 5.0,
            },
            DiffResult {
                region_id: "2".to_string(),
                log2_fc: 0.5,
                p_value: 0.05,
                q_value: 0.0,
                mean_count_1: 5.0,
                mean_count_2: 4.0,
            },
        ];

        apply_bh_correction(&mut results);
        assert!(results[0].q_value <= results[1].q_value);
    }
}
