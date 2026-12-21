//! Validate a row-major array shape once and reuse exact checked offsets and borrowed views.

/// Invalid array size or cell budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeError {
    /// A stride or cell count exceeds host representation.
    Overflow,
    /// Cell count exceeds supplied budget.
    Budget,
}

/// Invalid coordinate in a validated shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateError {
    /// One axis coordinate exceeds its dimension.
    Axis {
        /// Axis position.
        axis: usize,
        /// Supplied coordinate.
        coordinate: usize,
    },
    /// Linear index is outside the validated shape.
    Linear(usize),
    /// Coordinate arithmetic cannot be represented.
    Overflow,
}

/// Buffer length disagrees with shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShapeMismatch {
    /// Required cell count.
    pub expected: usize,
    /// Actual source slice length.
    pub actual: usize,
}

/// Validated row-major dimensions and strides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowMajorShape<const N: usize> {
    dimensions: [usize; N],
    strides: [usize; N],
    cells: usize,
}

impl<const N: usize> RowMajorShape<N> {
    /// Validate dimensions and compute exact row-major strides.
    ///
    /// # Errors
    /// Rejects unrepresentable stride or cell products and exceeded cell budget.
    pub fn new(dimensions: [usize; N], max_cells: usize) -> Result<Self, ShapeError> {
        let mut strides = [0; N];
        let mut cells = 1_usize;
        for (&dimension, stride) in dimensions.iter().rev().zip(strides.iter_mut().rev()) {
            *stride = cells;
            cells = cells.checked_mul(dimension).ok_or(ShapeError::Overflow)?;
        }
        if cells > max_cells {
            return Err(ShapeError::Budget);
        }
        Ok(Self {
            dimensions,
            strides,
            cells,
        })
    }

    /// Borrow array dimensions.
    #[must_use]
    pub const fn dimensions(&self) -> &[usize; N] {
        &self.dimensions
    }

    /// Return exact number of cells.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.cells
    }

    /// Check if at least one dimension is zero.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.cells == 0
    }

    /// Translate axis coordinates into a flat offset.
    ///
    /// # Errors
    /// Reports an out-of-range axis or unrepresentable offset.
    pub fn offset(&self, coordinates: [usize; N]) -> Result<usize, CoordinateError> {
        let mut offset = 0_usize;
        for (axis, (&coordinate, (&dimension, &stride))) in coordinates
            .iter()
            .zip(self.dimensions.iter().zip(&self.strides))
            .enumerate()
        {
            if coordinate >= dimension {
                return Err(CoordinateError::Axis { axis, coordinate });
            }
            offset = offset
                .checked_add(
                    coordinate
                        .checked_mul(stride)
                        .ok_or(CoordinateError::Overflow)?,
                )
                .ok_or(CoordinateError::Overflow)?;
        }
        Ok(offset)
    }

    /// Translate a valid flat offset back to axis coordinates.
    ///
    /// # Errors
    /// Reports an out-of-range linear position or arithmetic failure.
    pub fn coordinates(&self, mut index: usize) -> Result<[usize; N], CoordinateError> {
        if index >= self.cells {
            return Err(CoordinateError::Linear(index));
        }
        let mut result = [0; N];
        for (coordinate, &stride) in result.iter_mut().zip(&self.strides) {
            *coordinate = index.checked_div(stride).ok_or(CoordinateError::Overflow)?;
            index = index.checked_rem(stride).ok_or(CoordinateError::Overflow)?;
        }
        Ok(result)
    }

    /// Bind an immutable source slice to these dimensions.
    ///
    /// # Errors
    /// Reports length differing from exact shape cell count.
    pub fn bind<T>(self, values: &[T]) -> Result<RowMajorView<'_, T, N>, ShapeMismatch> {
        if values.len() != self.cells {
            return Err(ShapeMismatch {
                expected: self.cells,
                actual: values.len(),
            });
        }
        Ok(RowMajorView {
            shape: self,
            values,
        })
    }
}

/// Borrowed flat values with a validated row-major shape.
pub struct RowMajorView<'a, T, const N: usize> {
    shape: RowMajorShape<N>,
    values: &'a [T],
}

impl<'a, T, const N: usize> RowMajorView<'a, T, N> {
    /// Borrow a cell by its axis coordinates.
    ///
    /// # Errors
    /// Reports invalid axis coordinate.
    pub fn get(&self, coordinates: [usize; N]) -> Result<&'a T, CoordinateError> {
        let offset = self.shape.offset(coordinates)?;
        self.values
            .get(offset)
            .ok_or(CoordinateError::Linear(offset))
    }

    /// Borrow validated array metadata.
    #[must_use]
    pub const fn shape(&self) -> &RowMajorShape<N> {
        &self.shape
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_non_square_coordinates_and_retains_borrowed_cells() {
        let shape = RowMajorShape::new([2, 3], 6).expect("valid");
        for index in 0..6 {
            let coordinates = shape.coordinates(index).expect("valid coordinate");
            assert_eq!(shape.offset(coordinates), Ok(index));
        }
        let values = [1, 2, 3, 4, 5, 6];
        let view = shape.bind(&values).expect("shape");
        assert!(std::ptr::eq(
            view.get([1, 2]).expect("cell"),
            std::ptr::from_ref(&values[5])
        ));
        assert_eq!(
            view.get([1, 3]),
            Err(CoordinateError::Axis {
                axis: 1,
                coordinate: 3
            })
        );
    }

    #[test]
    fn distinguishes_empty_scalar_budget_and_shape_failures() {
        let scalar = RowMajorShape::new([], 1).expect("scalar");
        assert_eq!(scalar.len(), 1);
        assert_eq!(scalar.offset([]), Ok(0));
        let empty = RowMajorShape::new([0, 4], 0).expect("empty");
        assert!(empty.is_empty());
        assert_eq!(empty.coordinates(0), Err(CoordinateError::Linear(0)));
        assert_eq!(
            RowMajorShape::new([usize::MAX, 2], usize::MAX),
            Err(ShapeError::Overflow)
        );
        assert_eq!(RowMajorShape::new([2, 3], 5), Err(ShapeError::Budget));
        assert_eq!(
            RowMajorShape::new([2, 3], 6)
                .expect("shape")
                .bind(&[1])
                .err(),
            Some(ShapeMismatch {
                expected: 6,
                actual: 1
            })
        );
    }
}
