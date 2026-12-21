use glam::Vec2;
use itertools::Itertools;
use ndarray::{ArrayView1, s};
use ndarray_stats::QuantileExt;

use crate::{
    coord::{IndexTransform, SpecRelativeToSpecNormalized, observed_index, spec_relative},
    spectrogram::Spectrogram,
    util::idx_clamp,
};

#[derive(Debug, Clone, Copy)]
pub enum SignalDetectionMethod {
    /// Use rfplot's `fit_trace()` algorithm to find signals.
    ///
    /// This finds the frequency with the maximum power at each time slice. If this power deviates
    /// from the mean (over the track window) by more than the threshold, the point is marked as a
    /// signal.
    FitTrace { sigma: f32 },
}

/// Finds signals in a spectrogram.
/// TODO: Should this take & return spec_normalized? `track_bw` is normalized already!
pub fn find_signals(
    spectrogram: &Spectrogram,
    y_ranges: Option<&[Vec2]>,
    track_points: &[observed_index::Point],
    track_bw: f32,
    method: SignalDetectionMethod,
) -> anyhow::Result<Vec<observed_index::Point>> {
    let shape = spectrogram.shape();
    let tf = IndexTransform::new(shape, spectrogram.bw, &spectrogram.timestamps, y_ranges);
    let data = spectrogram.data();
    let (nslices, nchan) = shape;

    // TODO: This will clamp x/y to bounds individually -> might change slope for out-of-bounds
    // points
    // let track_points = track_points.iter().map(|p| tf.point_to_index(*p));

    let half_bw = track_bw * 0.5 * nchan as f32;
    let mut signals = Vec::new();
    // We iterate over each pair of track points...
    for (a, b) in track_points.iter().tuple_windows() {
        let dt = b.0.x - a.0.x;
        let df = b.0.y - a.0.y;
        anyhow::ensure!(dt > 0.0, "Track points must be in increasing time order");
        let slope = df as f32 / dt as f32;

        let a_idx = tf.point_to_index(*a).0;
        let b_idx = tf.point_to_index(*b).0;
        let at = a.0.x;
        let af = a.0.y;
        for t_idx in a_idx..=b_idx {
            // ... and slice on the frequency axis to the window around the track line...
            let center_f = af + slope * (t_idx as f32 - at);
            let fmin = idx_clamp(center_f - half_bw, nchan);
            let fmax = idx_clamp(center_f + half_bw, nchan);
            let f_range = fmin..=fmax;
            let slice = data.slice(s![t_idx, f_range.clone()]);

            // ... We find signals in each slice independently...
            let slice_signals = match method {
                SignalDetectionMethod::FitTrace { sigma } => find_signals_ft(slice, sigma),
            }?;

            // ... before converting the indices back to `observed_index` coordinates.
            signals.extend(
                slice_signals
                    .iter()
                    .map(|&f_idx| tf.index_to_point(t_idx, f_idx + fmin)),
            );
        }
    }
    Ok(signals)
}

fn find_signals_ft(data: ArrayView1<f32>, sigma_threshold: f32) -> anyhow::Result<Vec<usize>> {
    // fit_trace works on non-log data, so we need to convert back here
    let data = data.mapv(|v| 10.0_f32.powf(v / 10.0));
    let max_idx = data.argmax()?;
    let max = data[max_idx];
    let sum = data.sum() - max;
    let sq_sum = data.mapv(|v| v * v).sum() - max * max;
    let mean = sum / (data.len() as f32 - 1.0);
    let std_dev = ((sq_sum / (data.len() as f32 - 1.0)) - (mean * mean)).sqrt();
    let sigma = (max - mean) / std_dev;
    if sigma > sigma_threshold {
        Ok(vec![max_idx])
    } else {
        Ok(Vec::new())
    }
}

// TODO: Should this take & return spec_normalized?
pub fn centroid(
    spectrogram: &Spectrogram,
    y_ranges: Option<&[Vec2]>,
    rect: observed_index::Rectangle,
) -> Option<observed_index::Point> {
    let tf = IndexTransform::new(
        spectrogram.shape(),
        spectrogram.bw,
        &spectrogram.timestamps,
        y_ranges,
    );
    let data = spectrogram.data();

    let min_corner = observed_index::Point::new(rect.0.x, rect.0.y);
    let max_corner = observed_index::Point::new(rect.0.x + rect.0.width, rect.0.y + rect.0.height);
    let (t_min, f_min) = tf.point_to_index(min_corner);
    let (t_max, f_max) = tf.point_to_index(max_corner);
    let t_range = t_min..=t_max;
    let f_range = f_min..=f_max;

    let mut weight_sum = 0.0f32;
    let mut t_weighted_sum = 0.0f32;
    let mut f_weighted_sum = 0.0f32;
    for t_idx in t_range {
        for f_idx in f_range.clone() {
            let weight = 10.0_f32.powf(data[[t_idx, f_idx]] / 10.0);
            weight_sum += weight;
            t_weighted_sum += weight * t_idx as f32;
            f_weighted_sum += weight * f_idx as f32;
        }
    }

    if weight_sum <= 0.0 || !weight_sum.is_finite() {
        return None;
    }

    Some(observed_index::Point::new(
        t_weighted_sum / weight_sum,
        f_weighted_sum / weight_sum,
    ))
}

#[cfg(test)]
mod tests {
    use crate::{
        coord::{IndexTransform, SpecNormalizedToSpecRelative},
        util::sec_to_duration,
    };

    use super::*;
    use chrono::{DateTime, NaiveDate, Utc};
    use ndarray::{Array2, arr1};
    use uuid::Uuid;

    fn test_start() -> DateTime<Utc> {
        NaiveDate::from_ymd_opt(2024, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
    }

    /// Builds a `Spectrogram` from dB values, one slice per second, so that `t_scale == 1.0`.
    fn spec_from_db(data_db: Array2<f32>, bw: f32) -> Spectrogram {
        let (nslices, nchan) = data_db.dim();
        let power_bounds = data_db
            .iter()
            .cloned()
            .filter(|v| v.is_finite())
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
        Spectrogram {
            id: Uuid::new_v4(),
            freq: 437e6,
            bw,
            nchan,
            nslices,
            power_bounds,
            data: data_db.into(),
            timestamps: (0..nslices)
                .map(|i| test_start() + sec_to_duration(i as f64))
                .collect(),
            lengths: vec![1.0; nslices],
        }
    }

    #[test]
    fn flat_data_yields_no_signal() {
        // All bins at 0 dB → std_dev = 0 → sigma = NaN → no signal
        let data = arr1(&[0.0f32; 10]);
        let result = find_signals_ft(data.view(), 5.0).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn strong_peak_is_detected_at_correct_index() {
        // 9 bins at 0 dB, 1 bin at 30 dB → sigma = ∞ → signal detected
        let mut data = vec![0.0f32; 10];
        data[5] = 30.0;
        let data = arr1(&data);
        let result = find_signals_ft(data.view(), 5.0).unwrap();
        assert_eq!(result, vec![5]);
    }

    #[test]
    fn threshold_filters_weak_peaks() {
        // Use data with real variance where max is only slightly above mean
        // Values in dB → linear: vary around 1.0 with small spread
        let data = arr1(&[0.0f32, 0.5, -0.3, 0.2, -0.1, 0.4, -0.2, 0.3, 0.1, 0.6]);
        // With high threshold (20 sigma), this moderate peak should not be detected
        let result = find_signals_ft(data.view(), 20.0).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn find_signals_finds_peaks_along_track() {
        // 5 time slices x 6 channels, all bins at -inf dB (zero linear power) except one per slice.
        let mut data = Array2::from_elem((5, 6), f32::NEG_INFINITY);
        data[[0, 0]] = 0.0; // linear power 1.0
        data[[1, 1]] = 0.0;
        data[[2, 2]] = 0.0;
        data[[3, 3]] = 0.0;
        data[[4, 4]] = 0.0;
        let spec = spec_from_db(data, 6.0);
        let tf = IndexTransform::new(spec.shape(), spec.bw, &spec.timestamps, None);

        // t in [0.9, 3.1] -> t_idx in [0, 3] due to rounding. Slope is (6.0 - 0.1) / (3.1 - 0.9) = 2.68:
        // 0 -> 0.1 - 0.9 * 2.68 = -2.3 -> slice [0, 0] (clamped) -> no sigma, no signal
        // 1 -> 0.1 + 0.1 * 2.68 = 0.37 -> slice [0, 1] -> signal at (1,1)
        // 2 -> 0.1 + 1.1 * 2.68 = 3.05 -> slice [1, 3] -> signal at (2,2)
        // 3 -> 0.1 + 2.1 * 2.68 = 5.73 -> slice [4, 5] -> no signal
        let track_points = vec![
            observed_index::Point::new(0.9, 0.1),
            observed_index::Point::new(3.1, 6.0),
        ];
        let track_bw = 1.0 * 2.0 / spec.nchan as f32; // 2 bins wide in normalized coordinates
        let result = find_signals(
            &spec,
            None,
            &track_points,
            track_bw,
            SignalDetectionMethod::FitTrace { sigma: 5.0 },
        )
        .unwrap();

        assert_eq!(result.len(), 2);
        let (t0, f0) = tf.point_to_index(result[0]);
        let (t1, f1) = tf.point_to_index(result[1]);
        assert_eq!(t0, 1);
        assert_eq!(f0, 1);
        assert_eq!(t1, 2);
        assert_eq!(f1, 2);
    }

    // TODO: tests for find_signals() with doppler shift

    #[test]
    fn centroid_of_single_peak_is_at_that_bin() {
        // 5 time slices x 5 channels, all bins at -inf dB (zero linear power) except one.
        let mut data = Array2::from_elem((5, 5), f32::NEG_INFINITY);
        data[[2, 3]] = 0.0; // linear power 1.0
        let spec = spec_from_db(data, 5.0);

        let rect = observed_index::Rectangle::new(
            observed_index::Point::new(0.0, 0.0),
            observed_index::Size::new(5.0, 5.0),
        );
        let result = centroid(&spec, None, rect).unwrap();

        // nt = nf = 5 -> each index corresponds to 1/(5-1) = 1/4 = 0.25 in normalized coordinates
        // index 2 -> x = 2 * 1/4 = 0.5
        // index 3 -> y = 3 * 1/4 = 0.75
        assert!((result.0.x - 2.0).abs() < 1e-3, "x = {}", result.0.x);
        assert!((result.0.y - 3.0).abs() < 1e-3, "y = {}", result.0.y);
    }

    #[test]
    fn centroid_weights_by_power_between_two_peaks() {
        // 5x5 grid, all bins at -inf dB except two peaks of different power.
        let mut data = Array2::from_elem((5, 5), f32::NEG_INFINITY);
        data[[0, 0]] = 0.0; // linear power 1.0
        data[[4, 4]] = 10.0 * 3.0f32.log10(); // linear power 3.0
        let spec = spec_from_db(data, 5.0);

        let rect = observed_index::Rectangle::new(
            observed_index::Point::new(0.0, 0.0),
            observed_index::Size::new(5.0, 5.0),
        );
        let result = centroid(&spec, None, rect).unwrap();

        // Weighted index = (1*0 + 3*4) / (1+3) = 3.0 for both t and f.
        assert!((result.0.x - 3.0).abs() < 1e-6, "x = {}", result.0.x);
        assert!((result.0.y - 3.0).abs() < 1e-6, "y = {}", result.0.y);
    }

    #[test]
    fn centroid_restricts_to_rect_bounds() {
        // Peak outside the queried rect must not influence the result.
        let mut data = Array2::from_elem((5, 5), f32::NEG_INFINITY);
        data[[0, 0]] = 0.0; // inside the rect below
        data[[4, 4]] = 40.0; // huge power, but outside the rect
        let spec = spec_from_db(data, 5.0);

        // Rect covering only indices 0..=1 in both dimensions
        let rect = observed_index::Rectangle::new(
            observed_index::Point::new(0.0, 0.0),
            observed_index::Size::new(0.2, 0.2),
        );
        let result = centroid(&spec, None, rect).unwrap();

        assert!((result.0.x - 0.0).abs() < 1e-6, "x = {}", result.0.x);
        assert!((result.0.y - 0.0).abs() < 1e-6, "y = {}", result.0.y);
    }

    #[test]
    fn centroid_returns_none_when_rect_has_zero_power() {
        let data = Array2::from_elem((5, 5), f32::NEG_INFINITY);
        let spec = spec_from_db(data, 5.0);

        let rect = observed_index::Rectangle::new(
            observed_index::Point::new(0.0, 0.0),
            observed_index::Size::new(1.0, 1.0),
        );
        assert!(centroid(&spec, None, rect).is_none());
    }

    // TODO: tests for centroid() with doppler shift
}
