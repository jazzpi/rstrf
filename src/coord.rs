//! This module contains newtype wrappers for the iced Point/Vector types. The wrappers allow
//! type-stated transformations between different coordinate systems used in RFPlot.
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};

use duplicate::{duplicate, duplicate_item};

use crate::spectrogram::{self, Spectrogram, SpectrogramBounds};

// TODO: Update docstrings to reflect Doppler-corrected/non-Doppler-corrected coords.
#[duplicate_item(
    name mod_doc;
    [screen] ["Pixels in the spectrogram drawing area (i.e. sans axis labels). Origin top-left, y grows downward."];
    [plot_area] ["Normalized coordinates in the spectrogram drawing area. Origin bottom-left, y grows upward."];
    [spec_normalized] ["Normalized coordinates in the full spectrogram bounds. Origin `(start_time, center_freq - bw/2)`, y increases with frequency."];
    [spec_relative] ["`(sec, Hz)` coordinates in the spectrogram. Origin `(start_time, center_freq)`, y increases with frequency."];
    [observed_index] ["Indices in the full spectrogram bounds as recorded."]
)]
#[doc = mod_doc]
pub mod name {
    use duplicate::duplicate_item;
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Point(pub iced::Point);
    impl Point {
        pub fn new(x: f32, y: f32) -> Self {
            Self(iced::Point::new(x, y))
        }
    }

    #[duplicate_item(type_name; [Point]; [&Point])]
    impl From<type_name> for (f32, f32) {
        fn from(point: type_name) -> Self {
            (point.0.x, point.0.y)
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub struct Vector(pub iced::Vector);
    impl Vector {
        pub fn new(x: f32, y: f32) -> Self {
            Self(iced::Vector::new(x, y))
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub struct Size(pub iced::Size);
    impl Size {
        pub fn new(width: f32, height: f32) -> Self {
            Self(iced::Size::new(width, height))
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub struct Rectangle(pub iced::Rectangle);
    impl Rectangle {
        pub fn new(pos: Point, size: Size) -> Self {
            Self(iced::Rectangle::new(pos.0, size.0))
        }

        pub fn contains(&self, point: Point) -> bool {
            self.0.contains(point.0)
        }
    }
}

duplicate! {
    [name; [screen]; [plot_area]; [spec_normalized]; [spec_relative]; [observed_index]]

    // Point
    impl Sub for name::Point {
        type Output = name::Vector;
        fn sub(self, rhs: name::Point) -> Self::Output {
            name::Vector(self.0 - rhs.0)
        }
    }
    #[duplicate_item(
        trait_name fn_name;
        [Add] [add];
        [Sub] [sub]
    )]
    impl trait_name<name::Vector> for name::Point {
        type Output = name::Point;
        fn fn_name(self, rhs: name::Vector) -> Self::Output {
            name::Point(self.0.fn_name(rhs.0))
        }
    }

    // Vector
    #[duplicate_item(
        trait_name fn_name;
        [Add] [add];
        [Sub] [sub]
    )]
    impl trait_name for name::Vector {
        type Output = name::Vector;
        fn fn_name(self, rhs: name::Vector) -> Self::Output {
            name::Vector(self.0.fn_name(rhs.0))
        }
    }
    impl Mul<f32> for name::Vector {
        type Output = name::Vector;
        fn mul(self, rhs: f32) -> Self::Output {
            name::Vector(self.0.mul(rhs))
        }
    }

    #[duplicate_item(
        trait_name fn_name;
        [AddAssign] [add_assign];
        [SubAssign] [sub_assign]
    )]
    impl trait_name<name::Vector> for name::Point {
        fn fn_name(&mut self, rhs: name::Vector) {
            self.0.fn_name(rhs.0);
        }
    }

    // TODO: Now that we don't use libcosmic's iced anymore, we should be able to add a few more
    // trait impls
}

#[duplicate_item(
    name;
    [ScreenToPlotArea]; [ScreenToSpecNormalized]; [ScreenToSpecRelative];
    [PlotAreaToScreen]; [PlotAreaToSpecNormalized]; [PlotAreaToSpecRelative];
    [SpecNormalizedToScreen]; [SpecNormalizedToPlotArea]; [SpecNormalizedToSpecRelative];
    [SpecRelativeToScreen]; [SpecRelativeToPlotArea]; [SpecRelativeToSpecNormalized]
)]
#[derive(Debug, Clone, Copy)]
pub struct name(Mat4);

duplicate! {
    [from to transform;
    [screen] [plot_area] [ScreenToPlotArea];
    [screen] [spec_normalized] [ScreenToSpecNormalized];
    [screen] [spec_relative] [ScreenToSpecRelative];
    [plot_area] [screen] [PlotAreaToScreen];
    [plot_area] [spec_normalized] [PlotAreaToSpecNormalized];
    [plot_area] [spec_relative] [PlotAreaToSpecRelative];
    [spec_normalized] [screen] [SpecNormalizedToScreen];
    [spec_normalized] [plot_area] [SpecNormalizedToPlotArea];
    [spec_normalized] [spec_relative] [SpecNormalizedToSpecRelative];
    [spec_relative] [screen] [SpecRelativeToScreen];
    [spec_relative] [plot_area] [SpecRelativeToPlotArea];
    [spec_relative] [spec_normalized] [SpecRelativeToSpecNormalized]]
    // Would be real nice if we could just use iced's impl Mul<Transformation> here... But we can't
    // construct arbitrary Transformations, so we need to use Mat4s instead and re-implement the
    // Muls here.
    impl Mul<transform> for from::Point {
        type Output = to::Point;
        fn mul(self, tf: transform) -> Self::Output {
            let result = tf.0.mul_vec4(Vec4::new(self.0.x, self.0.y, 1.0, 1.0));
            to::Point(iced::Point::new(result.x, result.y))
        }
    }

    impl Mul<transform> for from::Vector {
        type Output = to::Vector;
        fn mul(self, tf: transform) -> Self::Output {
            let result = tf.0.mul_vec4(Vec4::new(self.0.x, self.0.y, 1.0, 0.0));
            to::Vector(iced::Vector::new(result.x, result.y))
        }
    }

    impl Mul<transform> for from::Size {
        type Output = to::Size;
        fn mul(self, tf: transform) -> Self::Output {
            let result = tf.0.mul_vec4(Vec4::new(
                self.0.width,
                self.0.height,
                1.0,
                0.0,
            ));
            to::Size(iced::Size::new(result.x, result.y))
        }
    }

    impl Mul<transform> for from::Rectangle {
        type Output = to::Rectangle;
        fn mul(self, tf: transform) -> Self::Output {
            let position = from::Point(self.0.position());
            let size = from::Size(self.0.size());

            to::Rectangle::new(position * tf, size * tf)
        }
    }
}

// Converting between `SpecNormalized` and `ObservedIndex` is not an affine transform (unlike the
// other transforms), because the shift in frequency can be different at each time slice.
//
// So it can't be represented by a Mat4; instead, we use [DopplerCorrection]'s `y_ranges`. To keep
// this distinction clear, this does not follow the `Mul<Transform>` pattern of the other
// transforms.
#[derive(Clone)]
pub struct IndexTransform<'a> {
    nslices: usize,
    nchan: usize,
    y_ranges: Option<&'a [Vec2]>,
}

impl<'a> IndexTransform<'a> {
    pub fn new((nslices, nchan): (usize, usize), y_ranges: Option<&'a [Vec2]>) -> Self {
        Self {
            nslices,
            nchan,
            y_ranges,
        }
    }

    pub fn point_to_index(&self, point: observed_index::Point) -> (usize, usize) {
        (
            slice_index(point.0.x, self.nslices),
            slice_index(point.0.y, self.nchan),
        )
    }

    pub fn index_to_point(&self, t: usize, f: usize) -> observed_index::Point {
        observed_index::Point::new(t as f32, f as f32)
    }
}

/// From a (non-normalized) coordinate, returns the corresponding index in a slice of length `len`,
/// clamping to the range `[0, len-1]`.
fn slice_index(x: f32, len: usize) -> usize {
    (x.floor().max(0.0) as usize).min(len - 1)
}

/// Like `slice_index`, but takes a normalized coordinate in `[0, 1]`.
fn slice_index_norm(x: f32, len: usize) -> usize {
    slice_index(x * len as f32, len)
}

impl<'a> Mul<IndexTransform<'a>> for spec_normalized::Point {
    type Output = observed_index::Point;
    fn mul(self, tf: IndexTransform<'a>) -> Self::Output {
        let offset = tf
            .y_ranges
            .map(|r| r[slice_index_norm(self.0.x, tf.nslices)].x)
            .unwrap_or(0.0);
        observed_index::Point::new(
            // TODO: This should take into account the actual slice lengths
            self.0.x * tf.nslices as f32,
            self.0.y * tf.nchan as f32 - offset,
        )
    }
}

impl<'a> Mul<IndexTransform<'a>> for observed_index::Point {
    type Output = spec_normalized::Point;
    fn mul(self, tf: IndexTransform<'a>) -> Self::Output {
        // TODO: This should take into account the actual slice lengths
        let x = self.0.x / tf.nslices as f32;
        // TODO: DRY with the other direction. Also feels stupid to divide and then multiply by nt.
        let offset = tf
            .y_ranges
            .map(|r| r[slice_index_norm(x, tf.nslices)].x)
            .unwrap_or(0.0);
        let y = (self.0.y + offset) / tf.nchan as f32;
        spec_normalized::Point::new(x, y)
    }
}

impl ScreenToPlotArea {
    pub fn new(size: &screen::Size) -> Self {
        let scale = Vec3::new(1.0 / size.0.width, -1.0 / size.0.height, 1.0);
        let translation = Vec3::new(0.0, 1.0, 0.0);
        Self(Mat4::from_scale_rotation_translation(
            scale,
            Quat::IDENTITY,
            translation,
        ))
    }
}
impl PlotAreaToSpecNormalized {
    pub fn new(bounds: &spec_normalized::Rectangle) -> Self {
        let scale = Vec3::new(bounds.0.width, bounds.0.height, 1.0);
        let translation = Vec3::new(bounds.0.x, bounds.0.y, 0.0);
        Self(Mat4::from_scale_rotation_translation(
            scale,
            Quat::IDENTITY,
            translation,
        ))
    }
}
impl SpecNormalizedToSpecRelative {
    pub fn new(bounds: &spec_relative::Rectangle) -> Self {
        let scale = Vec3::new(bounds.0.width, bounds.0.height, 1.0);
        let translation = Vec3::new(bounds.0.x, bounds.0.y, 0.0);
        Self(Mat4::from_scale_rotation_translation(
            scale,
            Quat::IDENTITY,
            translation,
        ))
    }
}

impl ScreenToSpecNormalized {
    pub fn new(size: &screen::Size, bounds: &spec_normalized::Rectangle) -> Self {
        Self(PlotAreaToSpecNormalized::new(bounds).0 * ScreenToPlotArea::new(size).0)
    }
}
impl ScreenToSpecRelative {
    pub fn new(
        size: &screen::Size,
        norm_bounds: &spec_normalized::Rectangle,
        rel_bounds: &spec_relative::Rectangle,
    ) -> Self {
        Self(
            SpecNormalizedToSpecRelative::new(rel_bounds).0
                * PlotAreaToSpecNormalized::new(norm_bounds).0
                * ScreenToPlotArea::new(size).0,
        )
    }
}
impl PlotAreaToScreen {
    pub fn new(size: &screen::Size) -> Self {
        Self(ScreenToPlotArea::new(size).0.inverse())
    }
}
impl PlotAreaToSpecRelative {
    pub fn new(
        norm_bounds: &spec_normalized::Rectangle,
        rel_bounds: &spec_relative::Rectangle,
    ) -> Self {
        Self(
            SpecNormalizedToSpecRelative::new(rel_bounds).0
                * PlotAreaToSpecNormalized::new(norm_bounds).0,
        )
    }
}
impl SpecNormalizedToScreen {
    pub fn new(size: &screen::Size, bounds: &spec_normalized::Rectangle) -> Self {
        Self(ScreenToSpecNormalized::new(size, bounds).0.inverse())
    }
}
impl SpecNormalizedToPlotArea {
    pub fn new(bounds: &spec_normalized::Rectangle) -> Self {
        Self(PlotAreaToSpecNormalized::new(bounds).0.inverse())
    }
}
impl SpecRelativeToScreen {
    pub fn new(
        size: &screen::Size,
        norm_bounds: &spec_normalized::Rectangle,
        rel_bounds: &spec_relative::Rectangle,
    ) -> Self {
        Self(
            ScreenToSpecRelative::new(size, norm_bounds, rel_bounds)
                .0
                .inverse(),
        )
    }
}
impl SpecRelativeToPlotArea {
    pub fn new(
        norm_bounds: &spec_normalized::Rectangle,
        rel_bounds: &spec_relative::Rectangle,
    ) -> Self {
        Self(
            PlotAreaToSpecRelative::new(norm_bounds, rel_bounds)
                .0
                .inverse(),
        )
    }
}
impl SpecRelativeToSpecNormalized {
    pub fn new(bounds: &spec_relative::Rectangle) -> Self {
        Self(SpecNormalizedToSpecRelative::new(bounds).0.inverse())
    }

    pub fn from_absolute(bounds: &SpectrogramBounds) -> Self {
        let bw = bounds.freq_range.end - bounds.freq_range.start;
        let relative = spec_relative::Rectangle::new(
            spec_relative::Point::new(0.0, -bw / 2.0),
            spec_relative::Size::new(
                (bounds.time_range.end - bounds.time_range.start).as_seconds_f32(),
                bw,
            ),
        );
        Self::new(&relative)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen_size(w: f32, h: f32) -> screen::Size {
        screen::Size::new(w, h)
    }

    fn norm_bounds(x: f32, y: f32, w: f32, h: f32) -> spec_normalized::Rectangle {
        spec_normalized::Rectangle::new(
            spec_normalized::Point::new(x, y),
            spec_normalized::Size::new(w, h),
        )
    }

    fn rel_bounds(x: f32, y: f32, w: f32, h: f32) -> spec_relative::Rectangle {
        spec_relative::Rectangle::new(
            spec_relative::Point::new(x, y),
            spec_relative::Size::new(w, h),
        )
    }

    #[test]
    fn screen_to_plot_area_maps_center() {
        let tf = ScreenToPlotArea::new(&screen_size(100.0, 100.0));
        let center = screen::Point::new(50.0, 50.0);
        let result = center * tf;
        assert!((result.0.x - 0.5).abs() < 1e-5, "x={}", result.0.x);
        assert!((result.0.y - 0.5).abs() < 1e-5, "y={}", result.0.y);
    }

    #[test]
    fn screen_to_plot_area_maps_top_left_to_origin() {
        let tf = ScreenToPlotArea::new(&screen_size(100.0, 100.0));
        let top_left = screen::Point::new(0.0, 0.0);
        let result = top_left * tf;
        assert!((result.0.x - 0.0).abs() < 1e-5);
        assert!((result.0.y - 1.0).abs() < 1e-5);
    }

    #[test]
    fn plot_area_to_screen_is_inverse_of_screen_to_plot_area() {
        let size = screen_size(800.0, 600.0);
        let forward = ScreenToPlotArea::new(&size);
        let backward = PlotAreaToScreen::new(&size);
        let p = screen::Point::new(200.0, 300.0);
        let roundtrip = (p * forward) * backward;
        assert!((roundtrip.0.x - p.0.x).abs() < 1e-3, "x={}", roundtrip.0.x);
        assert!((roundtrip.0.y - p.0.y).abs() < 1e-3, "y={}", roundtrip.0.y);
    }

    #[test]
    fn spec_normalized_to_relative_applies_scale_and_translation() {
        let bounds = rel_bounds(100.0, 200.0, 50.0, 80.0);
        let tf = SpecNormalizedToSpecRelative::new(&bounds);
        let p = spec_normalized::Point::new(0.0, 0.0);
        let result = p * tf;
        assert!((result.0.x - 100.0).abs() < 1e-4, "x={}", result.0.x);
        assert!((result.0.y - 200.0).abs() < 1e-4, "y={}", result.0.y);

        let p2 = spec_normalized::Point::new(1.0, 1.0);
        let result2 = p2 * tf;
        assert!((result2.0.x - 150.0).abs() < 1e-4, "x={}", result2.0.x);
        assert!((result2.0.y - 280.0).abs() < 1e-4, "y={}", result2.0.y);
    }

    #[test]
    fn screen_to_spec_relative_round_trips() {
        let size = screen_size(800.0, 600.0);
        let nb = norm_bounds(0.0, 0.0, 1.0, 1.0);
        let ab = rel_bounds(400e6, -50e3, 100e3, 100e3);
        let forward = ScreenToSpecRelative::new(&size, &nb, &ab);
        let backward = SpecRelativeToScreen::new(&size, &nb, &ab);
        let p = screen::Point::new(400.0, 300.0);
        let data_pt = p * forward;
        let roundtrip = data_pt * backward;
        assert!((roundtrip.0.x - p.0.x).abs() < 0.01, "x={}", roundtrip.0.x);
        assert!((roundtrip.0.y - p.0.y).abs() < 0.01, "y={}", roundtrip.0.y);
    }

    #[test]
    fn screen_to_spec_normalized_applies_scale_and_translation() {
        let size = screen_size(800.0, 600.0);
        let nb = norm_bounds(0.1, 0.2, 0.4, 0.6);
        let tf = ScreenToSpecNormalized::new(&size, &nb);
        // 1/4 from the left, 1/4 from the top
        let p = screen::Point::new(200.0, 150.0);
        let result = p * tf;
        // 0.1 + 1/4 * 0.4
        assert!((result.0.x - 0.2).abs() < 1e-4, "x={}", result.0.x);
        // 0.2 + 0.6 - 1/4 * 0.6
        assert!((result.0.y - 0.65).abs() < 1e-4, "y={}", result.0.y);
    }

    #[test]
    fn data_to_observed_applies_offset() {
        let y_ranges = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(0.1, 0.1),
            Vec2::new(0.2, 0.2),
        ];
        let tf = IndexTransform::new((3, 1), Some(&y_ranges));
        let p = spec_normalized::Point::new(0.5, 0.5);
        let result = p * tf;
        // x=0.5 -> index=1.5=1 -> offset=0.1
        assert!((result.0.x - 1.5).abs() < 1e-4, "x={}", result.0.x);
        assert!((result.0.y - 0.4).abs() < 1e-4, "y={}", result.0.y);
    }

    #[test]
    fn data_to_observed_with_no_ranges_only_scales() {
        let tf = IndexTransform::new((6, 6), None);
        let p = spec_normalized::Point::new(0.5, 0.5);
        let result = p * tf;
        assert!((result.0.x - 3.0).abs() < 1e-4, "x={}", result.0.x);
        assert!((result.0.y - 3.0).abs() < 1e-4, "y={}", result.0.y);
    }

    // TODO: Add tests for observed->data

    #[test]
    fn index_transform_round_trips() {
        let y_ranges = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(0.1, 0.1),
            Vec2::new(0.2, 0.2),
        ];
        let tf = IndexTransform::new((3, 5), Some(&y_ranges));
        let p = spec_normalized::Point::new(0.5, 0.5);
        let observed_pt = p * tf.clone();
        let roundtrip = observed_pt * tf;
        assert!((roundtrip.0.x - p.0.x).abs() < 1e-4, "x={}", roundtrip.0.x);
        assert!((roundtrip.0.y - p.0.y).abs() < 1e-4, "y={}", roundtrip.0.y);
    }

    // point_to_index / index_to_point tests
    #[test]
    fn index_transform_roundtrips_from_index() {
        let tf = IndexTransform::new((10, 20), None);
        let points = vec![(0, 0), (9, 19), (5, 10), (1, 18)];
        for (t_idx, f_idx) in points {
            let p = tf.index_to_point(t_idx, f_idx);
            let (t_idx2, f_idx2) = tf.point_to_index(p);
            assert_eq!(t_idx, t_idx2);
            assert_eq!(f_idx, f_idx2);
        }
    }

    #[test]
    fn index_transform_roundtrips_from_integer_point() {
        let tf = IndexTransform::new((10, 20), None);
        let points = vec![
            observed_index::Point::new(0.0, 0.0),
            observed_index::Point::new(9.0, 19.0),
            observed_index::Point::new(5.0, 10.0),
            observed_index::Point::new(1.0, 16.0),
        ];
        for p in points {
            let (t_idx, f_idx) = tf.point_to_index(p);
            let p2 = tf.index_to_point(t_idx, f_idx);
            assert!((p.0.x - p2.0.x).abs() < 1e-6);
            assert!((p.0.y - p2.0.y).abs() < 1e-6);
        }
    }

    #[test]
    fn point_to_index_rounds_down() {
        let tf = IndexTransform::new((10, 20), None);
        assert_eq!(
            tf.point_to_index(observed_index::Point::new(1.1, 5.1)),
            (1, 5)
        );
        assert_eq!(
            tf.point_to_index(observed_index::Point::new(8.9, 3.6)),
            (8, 3)
        );
        assert_eq!(
            tf.point_to_index(observed_index::Point::new(9.5, 19.5)),
            (9, 19)
        );
    }

    #[test]
    fn point_to_index_clamps_to_bounds() {
        let tf = IndexTransform::new((10, 20), None);
        let p = observed_index::Point::new(-1.0, -1.0);
        let (t_idx, f_idx) = tf.point_to_index(p);
        assert_eq!(t_idx, 0);
        assert_eq!(f_idx, 0);
        let p = observed_index::Point::new(10.0, 20.0);
        let (t_idx, f_idx) = tf.point_to_index(p);
        assert_eq!(t_idx, 9);
        assert_eq!(f_idx, 19);
    }

    #[test]
    fn point_vector_arithmetic() {
        let p = screen::Point::new(1.0, 2.0);
        let v = screen::Vector::new(3.0, 4.0);
        let sum = p + v;
        assert_eq!(sum.0.x, 4.0);
        assert_eq!(sum.0.y, 6.0);

        let diff = p - v;
        assert_eq!(diff.0.x, -2.0);
        assert_eq!(diff.0.y, -2.0);
    }

    #[test]
    fn vector_scalar_multiply() {
        let v = screen::Vector::new(2.0, 3.0);
        let scaled = v * 2.0;
        assert_eq!(scaled.0.x, 4.0);
        assert_eq!(scaled.0.y, 6.0);
    }

    #[test]
    fn point_subtract_gives_vector() {
        let a = screen::Point::new(5.0, 7.0);
        let b = screen::Point::new(2.0, 3.0);
        let v = a - b;
        assert_eq!(v.0.x, 3.0);
        assert_eq!(v.0.y, 4.0);
    }
}
