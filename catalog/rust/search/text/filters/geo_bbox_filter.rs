//! Integer micro-degree geographic bounding-box filter with antimeridian wrap.
//!
//! ```rust
//! use app_components::geo_bbox_filter::GeoBboxFilter;
//! type GeoBbox = app_components::geo_bbox_filter::GeoBbox;
//! type GeoPoint = app_components::geo_bbox_filter::GeoPoint;
//!
//! let mut filter = GeoBboxFilter::default();
//! let fiji = GeoPoint::new(-18_000_000, 178_000_000).map_err(|_| "point")?;
//! let samoa = GeoPoint::new(-14_000_000, -172_000_000).map_err(|_| "point")?;
//! let paris = GeoPoint::new(48_856_600, 2_352_200).map_err(|_| "point")?;
//! filter.replace(1, fiji);
//! filter.replace(2, samoa);
//! filter.replace(3, paris);
//!
//! let pacific = GeoBbox::new(-25_000_000, 0, 170_000_000, -165_000_000).map_err(|_| "box")?;
//! assert_eq!(filter.within_bbox(pacific), vec![1, 2]);
//! Ok::<(), &str>(())
//! ```

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

const MIN_LAT_MICRO: i32 = -90_000_000;
const MAX_LAT_MICRO: i32 = 90_000_000;
const MIN_LON_MICRO: i32 = -180_000_000;
const MAX_LON_MICRO: i32 = 180_000_000;

/// Validation failure returned by [`GeoPoint::new`] and [`GeoBbox::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeoError {
    /// Latitude micro-degrees fell outside `-90_000_000..=90_000_000`.
    InvalidLatitude {
        /// Supplied latitude in micro-degrees.
        lat_micro: i32,
    },
    /// Longitude micro-degrees fell outside `-180_000_000..=180_000_000`.
    InvalidLongitude {
        /// Supplied longitude in micro-degrees.
        lon_micro: i32,
    },
    /// Bounding box minimum latitude exceeded maximum latitude.
    InvertedLatitudeBounds {
        /// Supplied southern bound.
        min_lat_micro: i32,
        /// Supplied northern bound.
        max_lat_micro: i32,
    },
}

impl fmt::Display for GeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLatitude { lat_micro } => {
                write!(f, "latitude micro-degrees out of range: {lat_micro}")
            }
            Self::InvalidLongitude { lon_micro } => {
                write!(f, "longitude micro-degrees out of range: {lon_micro}")
            }
            Self::InvertedLatitudeBounds {
                min_lat_micro,
                max_lat_micro,
            } => write!(
                f,
                "min_lat_micro ({min_lat_micro}) exceeds max_lat_micro ({max_lat_micro})"
            ),
        }
    }
}

impl Error for GeoError {}

/// Validated geographic coordinate stored in integer micro-degrees (`10^-6` degree).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeoPoint {
    lat_micro: i32,
    lon_micro: i32,
}

impl GeoPoint {
    /// Constructs a validated coordinate in micro-degrees.
    ///
    /// # Errors
    /// Returns [`GeoError::InvalidLatitude`] if `lat_micro` is outside `[-90M..=90M]`
    /// or [`GeoError::InvalidLongitude`] if `lon_micro` is outside `[-180M..=180M]`.
    pub const fn new(lat_micro: i32, lon_micro: i32) -> Result<Self, GeoError> {
        if lat_micro < MIN_LAT_MICRO || lat_micro > MAX_LAT_MICRO {
            return Err(GeoError::InvalidLatitude { lat_micro });
        }
        if lon_micro < MIN_LON_MICRO || lon_micro > MAX_LON_MICRO {
            return Err(GeoError::InvalidLongitude { lon_micro });
        }
        Ok(Self {
            lat_micro,
            lon_micro,
        })
    }

    /// Latitude in micro-degrees (`-90_000_000..=90_000_000`).
    #[must_use]
    pub const fn lat_micro(self) -> i32 {
        self.lat_micro
    }

    /// Longitude in micro-degrees (`-180_000_000..=180_000_000`).
    #[must_use]
    pub const fn lon_micro(self) -> i32 {
        self.lon_micro
    }
}

/// Validated inclusive geographic bounding box in integer micro-degrees.
///
/// When `west_lon_micro > east_lon_micro`, the box wraps across the `±180°`
/// antimeridian and matches longitudes `>= west_lon_micro || <= east_lon_micro`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeoBbox {
    min_lat: i32,
    max_lat: i32,
    west_lon: i32,
    east_lon: i32,
}

impl GeoBbox {
    /// Constructs a validated bounding box in micro-degrees.
    ///
    /// # Errors
    /// Returns [`GeoError`] if any coordinate is out of range or `min_lat_micro > max_lat_micro`.
    pub const fn new(
        min_lat_micro: i32,
        max_lat_micro: i32,
        west_lon_micro: i32,
        east_lon_micro: i32,
    ) -> Result<Self, GeoError> {
        if min_lat_micro < MIN_LAT_MICRO || min_lat_micro > MAX_LAT_MICRO {
            return Err(GeoError::InvalidLatitude {
                lat_micro: min_lat_micro,
            });
        }
        if max_lat_micro < MIN_LAT_MICRO || max_lat_micro > MAX_LAT_MICRO {
            return Err(GeoError::InvalidLatitude {
                lat_micro: max_lat_micro,
            });
        }
        if min_lat_micro > max_lat_micro {
            return Err(GeoError::InvertedLatitudeBounds {
                min_lat_micro,
                max_lat_micro,
            });
        }
        if west_lon_micro < MIN_LON_MICRO || west_lon_micro > MAX_LON_MICRO {
            return Err(GeoError::InvalidLongitude {
                lon_micro: west_lon_micro,
            });
        }
        if east_lon_micro < MIN_LON_MICRO || east_lon_micro > MAX_LON_MICRO {
            return Err(GeoError::InvalidLongitude {
                lon_micro: east_lon_micro,
            });
        }
        Ok(Self {
            min_lat: min_lat_micro,
            max_lat: max_lat_micro,
            west_lon: west_lon_micro,
            east_lon: east_lon_micro,
        })
    }

    /// Returns `true` when `point` lies inside or on the boundary of this box.
    #[must_use]
    pub const fn contains(self, point: GeoPoint) -> bool {
        if point.lat_micro < self.min_lat || point.lat_micro > self.max_lat {
            return false;
        }
        self.contains_lon(point.lon_micro)
    }

    const fn contains_lon(self, lon_micro: i32) -> bool {
        if self.west_lon <= self.east_lon {
            lon_micro >= self.west_lon && lon_micro <= self.east_lon
        } else {
            lon_micro >= self.west_lon || lon_micro <= self.east_lon
        }
    }
}

/// Updatable integer micro-degree coordinate index supporting exact bounding-box
/// queries (including antimeridian wrap) without floating-point arithmetic.
#[derive(Clone, Debug, Default)]
pub struct GeoBboxFilter {
    points: BTreeMap<u64, GeoPoint>,
    by_lat: BTreeMap<i32, BTreeSet<u64>>,
}

impl GeoBboxFilter {
    /// Number of indexed points.
    #[must_use]
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Returns `true` when no points are indexed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Returns the stored coordinate for `id`, if present.
    #[must_use]
    pub fn get(&self, id: u64) -> Option<GeoPoint> {
        self.points.get(&id).copied()
    }

    /// Inserts or replaces the coordinate for `id`, returning its prior value.
    pub fn replace(&mut self, id: u64, point: GeoPoint) -> Option<GeoPoint> {
        let prev = self.points.insert(id, point);
        if let Some(old) = prev
            && let Some(bucket) = self.by_lat.get_mut(&old.lat_micro)
        {
            bucket.remove(&id);
            if bucket.is_empty() {
                self.by_lat.remove(&old.lat_micro);
            }
        }
        self.by_lat.entry(point.lat_micro).or_default().insert(id);
        prev
    }

    /// Removes `id` from the index, returning its prior coordinate if present.
    pub fn remove(&mut self, id: u64) -> Option<GeoPoint> {
        let old = self.points.remove(&id)?;
        if let Some(bucket) = self.by_lat.get_mut(&old.lat_micro) {
            bucket.remove(&id);
            if bucket.is_empty() {
                self.by_lat.remove(&old.lat_micro);
            }
        }
        Some(old)
    }

    /// Returns ascending IDs of all indexed points inside or on `bbox`.
    #[must_use]
    pub fn within_bbox(&self, bbox: GeoBbox) -> Vec<u64> {
        let mut matched = Vec::new();
        for ids in self
            .by_lat
            .range(bbox.min_lat..=bbox.max_lat)
            .map(|(_, ids)| ids)
        {
            for &id in ids {
                if let Some(&point) = self.points.get(&id)
                    && bbox.contains_lon(point.lon_micro)
                {
                    matched.push(id);
                }
            }
        }
        matched.sort_unstable();
        matched
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_micro_degree_coordinate_and_bbox_bounds() {
        assert_eq!(
            GeoPoint::new(-90_000_001, 0),
            Err(GeoError::InvalidLatitude {
                lat_micro: -90_000_001
            })
        );
        assert_eq!(
            GeoPoint::new(90_000_001, 0),
            Err(GeoError::InvalidLatitude {
                lat_micro: 90_000_001
            })
        );
        assert_eq!(
            GeoPoint::new(0, -180_000_001),
            Err(GeoError::InvalidLongitude {
                lon_micro: -180_000_001
            })
        );
        assert_eq!(
            GeoPoint::new(0, 180_000_001),
            Err(GeoError::InvalidLongitude {
                lon_micro: 180_000_001
            })
        );
        assert_eq!(
            GeoBbox::new(10_000_000, 5_000_000, 0, 10_000_000),
            Err(GeoError::InvertedLatitudeBounds {
                min_lat_micro: 10_000_000,
                max_lat_micro: 5_000_000
            })
        );
        let south_pole = GeoPoint::new(-90_000_000, -180_000_000).unwrap();
        assert_eq!(south_pole.lat_micro(), -90_000_000);
        assert_eq!(south_pole.lon_micro(), -180_000_000);
    }

    #[test]
    fn handles_exact_antimeridian_wrap_and_inclusive_edges() {
        let mut filter = GeoBboxFilter::default();
        filter.replace(30, GeoPoint::new(0, 180_000_000).unwrap());
        filter.replace(10, GeoPoint::new(0, -180_000_000).unwrap());
        filter.replace(20, GeoPoint::new(0, 170_000_000).unwrap());
        filter.replace(40, GeoPoint::new(0, -170_000_000).unwrap());
        filter.replace(50, GeoPoint::new(0, 169_999_999).unwrap());
        filter.replace(60, GeoPoint::new(0, -169_999_999).unwrap());

        let wrapped = GeoBbox::new(-1_000_000, 1_000_000, 170_000_000, -170_000_000).unwrap();
        assert_eq!(filter.within_bbox(wrapped), vec![10, 20, 30, 40]);

        let exact_point = GeoBbox::new(0, 0, 170_000_000, 170_000_000).unwrap();
        assert_eq!(filter.within_bbox(exact_point), vec![20]);

        let globe = GeoBbox::new(-90_000_000, 90_000_000, -180_000_000, 180_000_000).unwrap();
        assert_eq!(filter.within_bbox(globe), vec![10, 20, 30, 40, 50, 60]);
    }

    #[test]
    fn replaces_and_removes_points_without_leaving_stale_latitude_buckets() {
        let mut filter = GeoBboxFilter::default();
        let north = GeoPoint::new(50_000_000, 10_000_000).unwrap();
        let south = GeoPoint::new(-50_000_000, 10_000_000).unwrap();
        assert_eq!(filter.replace(1, north), None);
        assert_eq!(filter.replace(1, south), Some(north));
        assert_eq!(filter.get(1), Some(south));

        let north_box = GeoBbox::new(40_000_000, 60_000_000, 0, 20_000_000).unwrap();
        let south_box = GeoBbox::new(-60_000_000, -40_000_000, 0, 20_000_000).unwrap();
        assert_eq!(filter.within_bbox(north_box), []);
        assert_eq!(filter.within_bbox(south_box), vec![1]);
        assert_eq!(filter.remove(1), Some(south));
        assert_eq!(filter.remove(1), None);
        assert!(filter.is_empty());
        assert_eq!(filter.within_bbox(south_box), []);
    }
}
