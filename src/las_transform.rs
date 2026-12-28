use las::{Transform, Vector};

/// 1 mm, the scale of every axis whose extent fits in i32 at that precision.
pub(crate) const MIN_SCALE: f64 = 0.001;
/// Coarser scales are multiples of this step.
const QUANTUM: f64 = 1e-4;

/// Per-axis min/max bounds of the converted LAS points.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PointBounds {
    min: Vector<f64>,
    max: Vector<f64>,
}

impl Default for PointBounds {
    fn default() -> Self {
        Self {
            min: Vector {
                x: f64::INFINITY,
                y: f64::INFINITY,
                z: f64::INFINITY,
            },
            max: Vector {
                x: f64::NEG_INFINITY,
                y: f64::NEG_INFINITY,
                z: f64::NEG_INFINITY,
            },
        }
    }
}

impl PointBounds {
    /// The bounds of a single point.
    pub(crate) fn at(point: &las::Point) -> Self {
        let position = Vector {
            x: point.x,
            y: point.y,
            z: point.z,
        };
        Self {
            min: position,
            max: position,
        }
    }

    /// Expands the bounds to include the given point.
    pub(crate) fn update(&mut self, point: &las::Point) {
        self.merge(&Self::at(point));
    }

    /// Expands the bounds to include another set of bounds.
    pub(crate) fn merge(&mut self, other: &PointBounds) {
        self.min.x = self.min.x.min(other.min.x);
        self.min.y = self.min.y.min(other.min.y);
        self.min.z = self.min.z.min(other.min.z);
        self.max.x = self.max.x.max(other.max.x);
        self.max.y = self.max.y.max(other.max.y);
        self.max.z = self.max.z.max(other.max.z);
    }

    /// Returns true if no point was ever added to these bounds.
    fn is_empty(&self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y || self.min.z > self.max.z
    }

    /// The per-axis transforms that store every point inside these bounds.
    pub(crate) fn transforms(&self) -> Vector<Transform> {
        if self.is_empty() {
            let transform = Transform {
                scale: MIN_SCALE,
                offset: 0.0,
            };
            return Vector {
                x: transform,
                y: transform,
                z: transform,
            };
        }
        Vector {
            x: axis_transform(self.min.x, self.max.x),
            y: axis_transform(self.min.y, self.max.y),
            z: axis_transform(self.min.z, self.max.z),
        }
    }
}

/// The smallest scale at which `x` fits in the i32 a LAS coordinate is stored in.
fn find_smallest_scale(x: f64) -> f64 {
    let exact = x.abs() / f64::from(i32::MAX);
    if exact <= MIN_SCALE {
        return MIN_SCALE;
    }
    (exact / QUANTUM).ceil() * QUANTUM
}

/// Computes the LAS transform for one axis: the offset is the bounds midpoint
/// (rounded to whole meters for readable headers) and the scale is the
/// smallest quantized scale such that every value on the axis fits in i32
/// once the offset is subtracted.
fn axis_transform(min: f64, max: f64) -> Transform {
    let offset = ((min + max) / 2.0).round();
    let half_extent = (max - offset).abs().max((min - offset).abs());
    let scale = find_smallest_scale(half_extent);

    Transform { scale, offset }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that every value in [min, max] fits in i32 with the transform.
    fn assert_fits(transform: &las::Transform, min: f64, max: f64) {
        for value in [min, max] {
            let scaled = ((value - transform.offset) / transform.scale).round();
            assert!(
                scaled >= f64::from(i32::MIN) && scaled <= f64::from(i32::MAX),
                "Value {value} does not fit with scale {} and offset {}",
                transform.scale,
                transform.offset
            );
        }
    }

    #[test]
    fn test_find_smallest_scale_small_values() {
        assert_eq!(find_smallest_scale(0.0), MIN_SCALE);
        assert_eq!(find_smallest_scale(1.0), MIN_SCALE);
        assert_eq!(find_smallest_scale(1000.0), MIN_SCALE);
        assert_eq!(find_smallest_scale(-1000.0), MIN_SCALE);

        let max_with_min_scale = f64::from(i32::MAX) * MIN_SCALE;
        assert_eq!(find_smallest_scale(max_with_min_scale), MIN_SCALE);
    }

    #[test]
    fn test_find_smallest_scale_large_values() {
        let large_value = 1e10;
        let scale = find_smallest_scale(large_value);

        let scaled = (large_value / scale).round();
        assert!(scaled >= f64::from(i32::MIN));
        assert!(scaled <= f64::from(i32::MAX));

        let rounded_scale = (scale * 10000.0).round() / 10000.0;
        assert!((scale - rounded_scale).abs() < 1e-10);
    }

    #[test]
    fn test_find_smallest_scale_boundary() {
        let just_above = f64::from(i32::MAX) * MIN_SCALE + 1.0;
        let scale = find_smallest_scale(just_above);
        assert!(scale > MIN_SCALE);

        let scaled = (just_above / scale).round();
        assert!(scaled <= f64::from(i32::MAX));

        let half_step = f64::from(i32::MAX) * MIN_SCALE + (MIN_SCALE / 2.0);
        let s2 = find_smallest_scale(half_step);
        let scaled2 = (half_step / s2).round();
        assert!(scaled2 <= f64::from(i32::MAX));
    }

    #[test]
    fn test_find_smallest_scale_negative() {
        let negative_large = -1e10;
        let scale = find_smallest_scale(negative_large);

        let scaled = (negative_large / scale).round();
        assert!(scaled >= f64::from(i32::MIN));
        assert!(scaled <= f64::from(i32::MAX));
    }

    #[test]
    fn test_scale_precision() {
        let test_values = [2.15e9, 3.7e9, 5.5e9, 1e11, -2.15e9, -1e11];

        for value in test_values {
            let scale = find_smallest_scale(value);
            let multiplied = scale * 10000.0;
            assert!((multiplied - multiplied.round()).abs() < 1e-10);

            let theoretical_min = value.abs() / f64::from(i32::MAX);
            assert!(
                scale + 1e-12 >= theoretical_min,
                "Scale {scale} should be >= theoretical min {theoretical_min} for value {value}",
            );
        }
    }

    #[test]
    fn test_axis_transform_small_extent() {
        let transform = axis_transform(-10.0, 10.0);
        assert_eq!(transform.scale, MIN_SCALE);
        assert_eq!(transform.offset, 0.0);
        assert_fits(&transform, -10.0, 10.0);
    }

    #[test]
    fn test_axis_transform_georeferenced_utm() {
        let (min, max) = (5_000_000.0, 5_000_100.0);
        let transform = axis_transform(min, max);
        assert_eq!(transform.scale, MIN_SCALE);
        assert_eq!(transform.offset, 5_000_050.0);
        assert_fits(&transform, min, max);
    }

    #[test]
    fn test_axis_transform_large_extent() {
        let (min, max) = (-1e10, 1e10);
        let transform = axis_transform(min, max);
        assert!(transform.scale > MIN_SCALE);
        assert_fits(&transform, min, max);

        let multiplied = transform.scale * 10000.0;
        assert!((multiplied - multiplied.round()).abs() < 1e-10);
    }

    #[test]
    fn test_axis_transform_asymmetric_extent() {
        let (min, max) = (-3.5e6, 9.7e6 + 0.4321);
        let transform = axis_transform(min, max);
        assert_fits(&transform, min, max);
    }

    #[test]
    fn test_point_bounds_update_and_merge() {
        let mut bounds = PointBounds::default();
        assert!(bounds.is_empty());

        bounds.update(&las::Point {
            x: 1.0,
            y: -2.0,
            z: 3.0,
            ..Default::default()
        });
        bounds.update(&las::Point {
            x: -4.0,
            y: 5.0,
            z: 0.5,
            ..Default::default()
        });
        assert!(!bounds.is_empty());
        assert_eq!(bounds.min.x, -4.0);
        assert_eq!(bounds.max.x, 1.0);
        assert_eq!(bounds.min.y, -2.0);
        assert_eq!(bounds.max.y, 5.0);
        assert_eq!(bounds.min.z, 0.5);
        assert_eq!(bounds.max.z, 3.0);

        let mut other = PointBounds::default();
        other.update(&las::Point {
            x: 10.0,
            y: -20.0,
            z: 30.0,
            ..Default::default()
        });
        bounds.merge(&other);
        assert_eq!(bounds.max.x, 10.0);
        assert_eq!(bounds.min.y, -20.0);
        assert_eq!(bounds.max.z, 30.0);

        bounds.merge(&PointBounds::default());
        assert_eq!(bounds.min.x, -4.0);
        assert_eq!(bounds.max.x, 10.0);
    }
}
