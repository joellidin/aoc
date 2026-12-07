use std::{
    fmt::Debug,
    ops::{Add, Div, Mul, Rem, Sub},
};

/// A 2D vector with generic coordinates.
///
/// This struct represents a 2D point or vector with components `x` and `y`.
/// It supports various numeric types (e.g., `i32`, `i64`, `u32`, `usize`)
/// as long as they implement `TryFrom<i64>` and `Debug`.
///
/// # Construction
///
/// `Vec2` does not provide direct constructors. Instead, you can create a `Vec2`
/// from tuples using the `From` trait. Any pair of integers that can be
/// represented by `i64` and then converted into `T` can be used:
///
/// ```
/// # use aoc_utils::vec::Vec2;
/// // From a tuple of `i32`:
/// let v: Vec2<i32> = (10_i32, -20_i32).into();
/// assert_eq!(v.x, 10);
/// assert_eq!(v.y, -20);
///
/// // From a tuple of `u32`:
/// let v: Vec2<u32> = (42_u32, 100_u32).into();
/// assert_eq!(v.x, 42);
/// assert_eq!(v.y, 100);
/// ```
///
/// # Panics
///
/// The `From` conversions panic if the conversion from `i64` to `T` fails.
/// This can occur if the value is out of `T`'s representable range
/// (e.g., passing a negative number for an unsigned type or a large number
/// that doesn't fit in `T`).
#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone, Copy)]
pub struct Vec2<T>
where
    T: TryFrom<i64> + TryInto<usize> + Debug,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    /// The x-coordinate.
    pub x: T,
    /// The y-coordinate.
    pub y: T,
}

impl<T> Vec2<T>
where
    T: TryFrom<i64> + TryInto<usize> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    /// Returns the row index (`i`) as `usize`.
    ///
    /// This is a shorthand accessor for the row (y-coordinate).
    /// Equivalent to `self.y` cast to `usize`.
    ///
    /// # Panics
    ///
    /// Panics if the conversion to `usize` fails.
    pub fn i(&self) -> usize {
        self.y
            .try_into()
            .expect("y should be non-negative to use as a row index")
    }

    /// Returns the column index (`j`) as `usize`.
    ///
    /// This is a shorthand accessor for the column (x-coordinate).
    /// Equivalent to `self.x` cast to `usize`.
    ///
    /// # Panics
    ///
    /// Panics if the conversion to `usize` fails.
    pub fn j(&self) -> usize {
        self.x
            .try_into()
            .expect("x should be non-negative to use as a column index")
    }
}

impl<T> Vec2<T>
where
    T: TryFrom<i64>
        + TryInto<usize>
        + Add<Output = T>
        + Sub<Output = T>
        + Mul<Output = T>
        + Rem<Output = T>
        + Debug
        + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    /// Returns the dot product, `self.x * other.x + self.y * other.y`.
    ///
    /// It is 0 when the vectors are at a right angle, positive when they point
    /// roughly the same way, and negative when they point roughly opposite ways.
    ///
    /// # Example
    ///
    /// ```rust
    /// use aoc_utils::vec::Vec2;
    ///
    /// let right = Vec2 { x: 1, y: 0 };
    /// let up = Vec2 { x: 0, y: 1 };
    ///
    /// assert_eq!(right.dot(up), 0);
    /// assert_eq!(Vec2 { x: 3, y: -4 }.dot(Vec2 { x: 2, y: 5 }), -14);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics in debug builds if the result overflows.
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y
    }

    /// Returns the 2D cross product, `self.x * other.y - self.y * other.x`.
    ///
    /// This is the `z` part of the 3D cross product, and the signed area of the
    /// parallelogram the two vectors span. Its sign says which way `other`
    /// turns from `self`: positive is counterclockwise when y points up
    /// (clockwise on a grid where y grows downward), negative is the other way,
    /// and 0 means the vectors are parallel.
    ///
    /// Summing it over each pair of neighbouring corners of a polygon gives
    /// twice the polygon's area (the shoelace formula).
    ///
    /// # Example
    ///
    /// ```rust
    /// use aoc_utils::vec::Vec2;
    ///
    /// let corners = [
    ///     Vec2 { x: 0, y: 0 },
    ///     Vec2 { x: 4, y: 0 },
    ///     Vec2 { x: 4, y: 3 },
    ///     Vec2 { x: 0, y: 3 },
    /// ];
    /// let twice_area: i32 = (0..corners.len())
    ///     .map(|i| corners[i].cross(corners[(i + 1) % corners.len()]))
    ///     .sum();
    ///
    /// assert_eq!(twice_area / 2, 12);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics in debug builds if the result overflows, which includes going
    /// below zero for an unsigned `T`.
    pub fn cross(self, other: Self) -> T {
        self.x * other.y - self.y * other.x
    }

    /// Wraps each component into `0..size`, like `rem_euclid` on integers.
    ///
    /// Unlike `%`, the result is never negative: `-1 % 5` is `-1`, but `-1`
    /// wraps to `4`. Use it to keep a position on a grid whose edges wrap
    /// around. Every component of `size` must be positive.
    ///
    /// # Example
    ///
    /// ```rust
    /// use aoc_utils::vec::Vec2;
    ///
    /// let size = Vec2 { x: 10, y: 6 };
    /// let start = Vec2 { x: 3, y: 1 };
    /// let velocity = Vec2 { x: -2, y: 5 };
    /// let after_100_steps = (start + velocity * 100).rem_euclid(size);
    ///
    /// assert_eq!(after_100_steps, Vec2 { x: 3, y: 3 });
    /// ```
    ///
    /// # Panics
    ///
    /// Panics in every build if a component of `size` is zero. In debug builds
    /// it also panics if a component of `size` is more than half of `T`'s
    /// maximum, since the wrapping adds `size` once.
    pub fn rem_euclid(self, size: Self) -> Self {
        Vec2 {
            x: (self.x % size.x + size.x) % size.x,
            y: (self.y % size.y + size.y) % size.y,
        }
    }
}

/// Implements the `Add` trait for `Vec2<T>`.
///
/// This allows adding two instances of `Vec2<T>` element-wise, returning a new `Vec2<T>`.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Ensures conversion from `i64` when needed.
///   - `TryInto<usize>`: Supports casting to `usize` for compatibility.
///   - `Add<Output = T>`: Supports addition.
///   - `Debug`: Enables debug output.
///   - `Copy`: Allows value copying.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Addition
///
/// - `x` is added with `other.x`.
/// - `y` is added with `other.y`.
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec2;
///
/// let v1: Vec2<i32> = Vec2 { x: 10, y: 20 };
/// let v2: Vec2<i32> = Vec2 { x: 5, y: 15 };
/// let result = v1 + v2;
///
/// assert_eq!(result, Vec2 { x: 15, y: 35 });
/// ```
impl<T> Add for Vec2<T>
where
    T: TryFrom<i64> + TryInto<usize> + Add<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Adds two `Vec2<T>` instances element-wise.
    ///
    /// - Returns a new `Vec2<T>` where:
    ///   - `x = self.x + other.x`
    ///   - `y = self.y + other.y`
    ///
    /// # Panics
    ///
    /// This function **does not panic**, assuming `T` supports safe addition.
    fn add(self, other: Self) -> Self::Output {
        Vec2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

/// Implements the `Add` trait for adding a tuple `(T, T)` to a `Vec2<T>`.
///
/// This allows adding a 2-tuple directly to a `Vec2<T>` instance, performing element-wise addition.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Enables conversion from `i64`.
///   - `TryInto<usize>`: Supports casting to `usize`.
///   - `Add<Output = T>`: Supports addition.
///   - `Debug`: Required for debug output.
///   - `Copy`: Required for copying values.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Addition
///
/// - `x` is added with `other.0`
/// - `y` is added with `other.1`
///
/// The result is a new `Vec2<T>` containing the summed values.
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec2;
///
/// let vec = Vec2 { x: 10, y: 20 };
/// let tuple = (5, 15);
/// let result = vec + tuple;
///
/// assert_eq!(result, Vec2 { x: 15, y: 35 });
/// ```
///
/// # Panics
///
/// This implementation **does not panic**, assuming `T` supports safe addition.
impl<T> Add<(T, T)> for Vec2<T>
where
    T: TryFrom<i64> + TryInto<usize> + Add<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Adds a tuple `(T, T)` to a `Vec2<T>` element-wise.
    ///
    /// - Returns a new `Vec2<T>` where:
    ///   - `x = self.x + other.0`
    ///   - `y = self.y + other.1`
    ///
    /// # Panics
    ///
    /// This function **does not panic**, assuming `T` supports safe addition.
    fn add(self, other: (T, T)) -> Self::Output {
        Vec2 {
            x: self.x + other.0,
            y: self.y + other.1,
        }
    }
}

/// Implements the `Sub` trait for `Vec2<T>`.
///
/// This allows subtracting one `Vec2<T>` from another element-wise, returning a new `Vec2<T>`.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Ensures conversion from `i64` when needed.
///   - `TryInto<usize>`: Supports casting to `usize` for compatibility.
///   - `Sub<Output = T>`: Supports subtraction.
///   - `Debug`: Enables debug output.
///   - `Copy`: Allows value copying.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Subtraction
///
/// - `other.x` is subtracted from `x`.
/// - `other.y` is subtracted from `y`.
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec2;
///
/// let v1: Vec2<i32> = Vec2 { x: 10, y: 20 };
/// let v2: Vec2<i32> = Vec2 { x: 5, y: 15 };
/// let result = v1 - v2;
///
/// assert_eq!(result, Vec2 { x: 5, y: 5 });
/// ```
///
/// # Panics
///
/// Panics in debug builds if a component overflows, for example when an
/// unsigned `T` would go below zero.
impl<T> Sub for Vec2<T>
where
    T: TryFrom<i64> + TryInto<usize> + Sub<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Subtracts `other` from `self` element-wise.
    ///
    /// - Returns a new `Vec2<T>` where:
    ///   - `x = self.x - other.x`
    ///   - `y = self.y - other.y`
    fn sub(self, other: Self) -> Self::Output {
        Vec2 {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

/// Implements the `Sub` trait for subtracting a tuple `(T, T)` from a `Vec2<T>`.
///
/// This allows subtracting a 2-tuple directly from a `Vec2<T>` instance, element-wise.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Enables conversion from `i64`.
///   - `TryInto<usize>`: Supports casting to `usize`.
///   - `Sub<Output = T>`: Supports subtraction.
///   - `Debug`: Required for debug output.
///   - `Copy`: Required for copying values.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Subtraction
///
/// - `other.0` is subtracted from `x`
/// - `other.1` is subtracted from `y`
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec2;
///
/// let vec = Vec2 { x: 10, y: 20 };
/// let tuple = (5, 15);
/// let result = vec - tuple;
///
/// assert_eq!(result, Vec2 { x: 5, y: 5 });
/// ```
///
/// # Panics
///
/// Panics in debug builds if a component overflows, for example when an
/// unsigned `T` would go below zero.
impl<T> Sub<(T, T)> for Vec2<T>
where
    T: TryFrom<i64> + TryInto<usize> + Sub<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Subtracts a tuple `(T, T)` from a `Vec2<T>` element-wise.
    ///
    /// - Returns a new `Vec2<T>` where:
    ///   - `x = self.x - other.0`
    ///   - `y = self.y - other.1`
    fn sub(self, other: (T, T)) -> Self::Output {
        Vec2 {
            x: self.x - other.0,
            y: self.y - other.1,
        }
    }
}

/// Implements the `Div` trait for dividing a `Vec2<T>` by a number.
///
/// This divides both components by the same value, for example to halve a sum
/// and get the midpoint of two points.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Enables conversion from `i64`.
///   - `TryInto<usize>`: Supports casting to `usize`.
///   - `Div<Output = T>`: Supports division.
///   - `Debug`: Required for debug output.
///   - `Copy`: Required for copying values.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Division
///
/// - `x` is divided by `rhs`
/// - `y` is divided by `rhs`
///
/// For integer types this rounds toward zero, like `/` on the components
/// themselves: `-7 / 2` is `-3`, not `-4`. Use `div_euclid` on the components
/// if you need to round down.
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec2;
///
/// let a = Vec2 { x: 2, y: 10 };
/// let b = Vec2 { x: 8, y: 20 };
/// let midpoint = (a + b) / 2;
///
/// assert_eq!(midpoint, Vec2 { x: 5, y: 15 });
/// ```
///
/// # Panics
///
/// Panics in every build if `rhs` is zero. For signed integers it also panics
/// when dividing the minimum value by `-1`, for example `i32::MIN / -1`.
impl<T> Div<T> for Vec2<T>
where
    T: TryFrom<i64> + TryInto<usize> + Div<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Divides each component of `self` by `rhs`.
    ///
    /// - Returns a new `Vec2<T>` where:
    ///   - `x = self.x / rhs`
    ///   - `y = self.y / rhs`
    fn div(self, rhs: T) -> Self::Output {
        Vec2 {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

/// Implements the `Mul` trait for multiplying a `Vec2<T>` by a number.
///
/// This multiplies both components by the same value, for example to take `n`
/// steps at once with `position + direction * n`.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Enables conversion from `i64`.
///   - `TryInto<usize>`: Supports casting to `usize`.
///   - `Mul<Output = T>`: Supports multiplication.
///   - `Debug`: Required for debug output.
///   - `Copy`: Required for copying values.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Multiplication
///
/// - `x` is multiplied by `rhs`
/// - `y` is multiplied by `rhs`
///
/// The number can go on either side: `2 * v` is the same as `v * 2`. The
/// left-hand form works for `i8`, `i16`, `i32`, `i64`, `isize` and their
/// unsigned versions.
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec2;
///
/// let position = Vec2 { x: 1, y: 2 };
/// let direction = Vec2 { x: 0, y: -1 };
/// let after_three_steps = position + direction * 3;
///
/// assert_eq!(after_three_steps, Vec2 { x: 1, y: -1 });
/// assert_eq!(3 * direction, direction * 3);
/// ```
///
/// # Panics
///
/// Panics in debug builds if a component overflows.
impl<T> Mul<T> for Vec2<T>
where
    T: TryFrom<i64> + TryInto<usize> + Mul<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Multiplies each component of `self` by `rhs`.
    ///
    /// - Returns a new `Vec2<T>` where:
    ///   - `x = self.x * rhs`
    ///   - `y = self.y * rhs`
    fn mul(self, rhs: T) -> Self::Output {
        Vec2 {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

/// Implements the `Mul` trait for multiplying two `Vec2<T>` element-wise.
///
/// Each component of one vector is multiplied by the matching component of the
/// other, which is called the Hadamard product. It is not the dot product (see
/// `dot`) or the cross product (see `cross`).
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Enables conversion from `i64`.
///   - `TryInto<usize>`: Supports casting to `usize`.
///   - `Mul<Output = T>`: Supports multiplication.
///   - `Debug`: Required for debug output.
///   - `Copy`: Required for copying values.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Multiplication
///
/// - `x` is multiplied by `other.x`
/// - `y` is multiplied by `other.y`
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec2;
///
/// // Flip the y axis, for example to turn grid coordinates (y down) into
/// // maths coordinates (y up)
/// let v = Vec2 { x: 3, y: 4 };
/// let flip_y = Vec2 { x: 1, y: -1 };
///
/// assert_eq!(v * flip_y, Vec2 { x: 3, y: -4 });
/// ```
///
/// # Panics
///
/// Panics in debug builds if a component overflows.
impl<T> Mul for Vec2<T>
where
    T: TryFrom<i64> + TryInto<usize> + Mul<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Multiplies `self` and `other` element-wise.
    ///
    /// - Returns a new `Vec2<T>` where:
    ///   - `x = self.x * other.x`
    ///   - `y = self.y * other.y`
    fn mul(self, other: Self) -> Self::Output {
        Vec2 {
            x: self.x * other.x,
            y: self.y * other.y,
        }
    }
}

/// A 3D vector with generic coordinates.
///
/// This struct represents a 3D point or vector with components `x`, `y`, and `z`.
/// It supports various numeric types (e.g., `i32`, `i64`, `u32`, `usize`)
/// as long as they implement `TryFrom<i64>` and `Debug`.
///
/// # Construction
///
/// `Vec3` does not provide direct constructors. Instead, you can create a `Vec3`
/// from tuples using the `From` trait. Any triplet of integers that can be
/// represented by `i64` and then converted into `T` can be used:
///
/// ```
/// # use aoc_utils::vec::Vec3;
/// // From a tuple of `i32`:
/// let v: Vec3<i32> = (10_i32, -20_i32, 30_i32).into();
/// assert_eq!(v.x, 10);
/// assert_eq!(v.y, -20);
/// assert_eq!(v.z, 30);
///
/// // From a tuple of `u64`:
/// let v: Vec3<i64> = (42_u64, 84_u64, 168_u64).into();
/// assert_eq!(v.x, 42);
/// assert_eq!(v.y, 84);
/// assert_eq!(v.z, 168);
/// ```
///
/// # Panics
///
/// The `From` conversions panic if the conversion from `i64` to `T` fails.
/// This might happen if `T` is an unsigned type and you provide a negative value,
/// or if the value exceeds `T`'s representable range.
#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone, Copy)]
pub struct Vec3<T>
where
    T: TryFrom<i64> + TryInto<usize> + Debug,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    /// The x-coordinate.
    pub x: T,
    /// The y-coordinate.
    pub y: T,
    /// The z-coordinate.
    pub z: T,
}

impl<T> Vec3<T>
where
    T: TryFrom<i64> + TryInto<usize> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    /// Returns the row index (`i`) as `usize`.
    ///
    /// This is a shorthand accessor for the row (y-coordinate).
    /// Equivalent to `self.y` cast to `usize`.
    ///
    /// # Panics
    ///
    /// Panics if the conversion to `usize` fails.
    pub fn i(&self) -> usize {
        self.y
            .try_into()
            .expect("y should be non-negative to use as a row index")
    }

    /// Returns the column index (`j`) as `usize`.
    ///
    /// This is a shorthand accessor for the column (x-coordinate).
    /// Equivalent to `self.x` cast to `usize`.
    ///
    /// # Panics
    ///
    /// Panics if the conversion to `usize` fails.
    pub fn j(&self) -> usize {
        self.x
            .try_into()
            .expect("x should be non-negative to use as a column index")
    }

    /// Returns the depth index (`k`) as `usize`.
    ///
    /// This is a shorthand accessor for the depth (z-coordinate).
    /// Equivalent to `self.z` cast to `usize`.
    ///
    /// # Panics
    ///
    /// Panics if the conversion to `usize` fails.
    pub fn k(&self) -> usize {
        self.z
            .try_into()
            .expect("z should be non-negative to use as a depth index")
    }
}

impl<T> Vec3<T>
where
    T: TryFrom<i64>
        + TryInto<usize>
        + Add<Output = T>
        + Sub<Output = T>
        + Mul<Output = T>
        + Rem<Output = T>
        + Debug
        + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    /// Returns the dot product, `self.x * other.x + self.y * other.y + self.z * other.z`.
    ///
    /// It is 0 when the vectors are at a right angle, positive when they point
    /// roughly the same way, and negative when they point roughly opposite ways.
    ///
    /// # Example
    ///
    /// ```rust
    /// use aoc_utils::vec::Vec3;
    ///
    /// let a = Vec3 { x: 1, y: 2, z: 3 };
    /// let b = Vec3 { x: 4, y: -5, z: 6 };
    ///
    /// assert_eq!(a.dot(b), 12);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics in debug builds if the result overflows.
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// Returns the cross product, a vector at a right angle to both `self` and `other`.
    ///
    /// Its direction follows the right-hand rule (`x` cross `y` is `z`), its
    /// length is the area of the parallelogram the two vectors span, and it is
    /// the zero vector when they are parallel.
    ///
    /// # Example
    ///
    /// ```rust
    /// use aoc_utils::vec::Vec3;
    ///
    /// let x = Vec3 { x: 1, y: 0, z: 0 };
    /// let y = Vec3 { x: 0, y: 1, z: 0 };
    ///
    /// assert_eq!(x.cross(y), Vec3 { x: 0, y: 0, z: 1 });
    /// ```
    ///
    /// # Panics
    ///
    /// Panics in debug builds if a component overflows, which includes going
    /// below zero for an unsigned `T`.
    pub fn cross(self, other: Self) -> Self {
        Vec3 {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    /// Wraps each component into `0..size`, like `rem_euclid` on integers.
    ///
    /// Unlike `%`, the result is never negative: `-1 % 5` is `-1`, but `-1`
    /// wraps to `4`. Use it to keep a position in a space whose edges wrap
    /// around. Every component of `size` must be positive.
    ///
    /// # Example
    ///
    /// ```rust
    /// use aoc_utils::vec::Vec3;
    ///
    /// let size = Vec3 { x: 5, y: 5, z: 5 };
    /// let position = Vec3 { x: -1, y: 7, z: 5 };
    ///
    /// assert_eq!(position.rem_euclid(size), Vec3 { x: 4, y: 2, z: 0 });
    /// ```
    ///
    /// # Panics
    ///
    /// Panics in every build if a component of `size` is zero. In debug builds
    /// it also panics if a component of `size` is more than half of `T`'s
    /// maximum, since the wrapping adds `size` once.
    pub fn rem_euclid(self, size: Self) -> Self {
        Vec3 {
            x: (self.x % size.x + size.x) % size.x,
            y: (self.y % size.y + size.y) % size.y,
            z: (self.z % size.z + size.z) % size.z,
        }
    }
}

/// Implements the `Add` trait for `Vec3<T>`.
///
/// This enables element-wise addition of two `Vec3<T>` instances, producing a new `Vec3<T>`.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Allows type conversion from `i64`.
///   - `TryInto<usize>`: Enables casting to `usize`.
///   - `Add<Output = T>`: Supports addition.
///   - `Debug`: Required for debug output.
///   - `Copy`: Allows value copying.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Addition
///
/// - `x` is added with `other.x`
/// - `y` is added with `other.y`
/// - `z` is added with `other.z`
///
/// The result is a new `Vec3<T>` containing the summed values.
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec3;
///
/// let vec1 = Vec3 { x: 10, y: 20, z: 30 };
/// let vec2 = Vec3 { x: 5, y: 15, z: 25 };
/// let result = vec1 + vec2;
///
/// assert_eq!(result, Vec3 { x: 15, y: 35, z: 55 });
/// ```
///
/// # Panics
///
/// This implementation **does not panic**, provided `T` supports safe addition.
impl<T> Add for Vec3<T>
where
    T: TryFrom<i64> + TryInto<usize> + Add<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Adds two `Vec3<T>` instances element-wise.
    ///
    /// - Returns a new `Vec3<T>` where:
    ///   - `x = self.x + other.x`
    ///   - `y = self.y + other.y`
    ///   - `z = self.z + other.z`
    ///
    /// # Panics
    ///
    /// This function **does not panic**, assuming `T` supports safe addition.
    fn add(self, other: Self) -> Self::Output {
        Vec3 {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }
}

/// Implements the `Add` trait for adding a tuple `(T, T, T)` to a `Vec3<T>`.
///
/// This allows adding a 3-tuple directly to a `Vec3<T>` instance, performing element-wise addition.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Allows type conversion from `i64`.
///   - `TryInto<usize>`: Enables casting to `usize`.
///   - `Add<Output = T>`: Supports addition.
///   - `Debug`: Required for debug output.
///   - `Copy`: Required to allow value copying.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Addition
///
/// - `x` is added with `other.0`
/// - `y` is added with `other.1`
/// - `z` is added with `other.2`
///
/// The result is a new `Vec3<T>` containing the summed values.
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec3;
///
/// let vec = Vec3 { x: 10, y: 20, z: 30 };
/// let tuple = (5, 15, 25);
/// let result = vec + tuple;
///
/// assert_eq!(result, Vec3 { x: 15, y: 35, z: 55 });
/// ```
///
/// # Panics
///
/// This implementation **does not panic**, provided `T` supports safe addition.
impl<T> Add<(T, T, T)> for Vec3<T>
where
    T: TryFrom<i64> + TryInto<usize> + Add<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Adds a tuple `(T, T, T)` to a `Vec3<T>` element-wise.
    ///
    /// - Returns a new `Vec3<T>` where:
    ///   - `x = self.x + other.0`
    ///   - `y = self.y + other.1`
    ///   - `z = self.z + other.2`
    ///
    /// # Panics
    ///
    /// This function **does not panic**, assuming `T` supports safe addition.
    fn add(self, other: (T, T, T)) -> Self::Output {
        Vec3 {
            x: self.x + other.0,
            y: self.y + other.1,
            z: self.z + other.2,
        }
    }
}

/// Implements the `Sub` trait for `Vec3<T>`.
///
/// This allows subtracting one `Vec3<T>` from another element-wise, returning a new `Vec3<T>`.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Allows type conversion from `i64`.
///   - `TryInto<usize>`: Enables casting to `usize`.
///   - `Sub<Output = T>`: Supports subtraction.
///   - `Debug`: Required for debug output.
///   - `Copy`: Allows value copying.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Subtraction
///
/// - `other.x` is subtracted from `x`
/// - `other.y` is subtracted from `y`
/// - `other.z` is subtracted from `z`
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec3;
///
/// let vec1 = Vec3 { x: 10, y: 20, z: 30 };
/// let vec2 = Vec3 { x: 5, y: 15, z: 25 };
/// let result = vec1 - vec2;
///
/// assert_eq!(result, Vec3 { x: 5, y: 5, z: 5 });
/// ```
///
/// # Panics
///
/// Panics in debug builds if a component overflows, for example when an
/// unsigned `T` would go below zero.
impl<T> Sub for Vec3<T>
where
    T: TryFrom<i64> + TryInto<usize> + Sub<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Subtracts `other` from `self` element-wise.
    ///
    /// - Returns a new `Vec3<T>` where:
    ///   - `x = self.x - other.x`
    ///   - `y = self.y - other.y`
    ///   - `z = self.z - other.z`
    fn sub(self, other: Self) -> Self::Output {
        Vec3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

/// Implements the `Sub` trait for subtracting a tuple `(T, T, T)` from a `Vec3<T>`.
///
/// This allows subtracting a 3-tuple directly from a `Vec3<T>` instance, element-wise.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Allows type conversion from `i64`.
///   - `TryInto<usize>`: Enables casting to `usize`.
///   - `Sub<Output = T>`: Supports subtraction.
///   - `Debug`: Required for debug output.
///   - `Copy`: Required to allow value copying.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Subtraction
///
/// - `other.0` is subtracted from `x`
/// - `other.1` is subtracted from `y`
/// - `other.2` is subtracted from `z`
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec3;
///
/// let vec = Vec3 { x: 10, y: 20, z: 30 };
/// let tuple = (5, 15, 25);
/// let result = vec - tuple;
///
/// assert_eq!(result, Vec3 { x: 5, y: 5, z: 5 });
/// ```
///
/// # Panics
///
/// Panics in debug builds if a component overflows, for example when an
/// unsigned `T` would go below zero.
impl<T> Sub<(T, T, T)> for Vec3<T>
where
    T: TryFrom<i64> + TryInto<usize> + Sub<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Subtracts a tuple `(T, T, T)` from a `Vec3<T>` element-wise.
    ///
    /// - Returns a new `Vec3<T>` where:
    ///   - `x = self.x - other.0`
    ///   - `y = self.y - other.1`
    ///   - `z = self.z - other.2`
    fn sub(self, other: (T, T, T)) -> Self::Output {
        Vec3 {
            x: self.x - other.0,
            y: self.y - other.1,
            z: self.z - other.2,
        }
    }
}

/// Implements the `Div` trait for dividing a `Vec3<T>` by a number.
///
/// This divides all three components by the same value, for example to halve
/// a sum and get the midpoint of two points.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Allows type conversion from `i64`.
///   - `TryInto<usize>`: Enables casting to `usize`.
///   - `Div<Output = T>`: Supports division.
///   - `Debug`: Required for debug output.
///   - `Copy`: Allows value copying.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Division
///
/// - `x` is divided by `rhs`
/// - `y` is divided by `rhs`
/// - `z` is divided by `rhs`
///
/// For integer types this rounds toward zero, like `/` on the components
/// themselves: `-7 / 2` is `-3`, not `-4`. Use `div_euclid` on the components
/// if you need to round down.
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec3;
///
/// let a = Vec3 { x: 2, y: 10, z: 4 };
/// let b = Vec3 { x: 8, y: 20, z: 6 };
/// let midpoint = (a + b) / 2;
///
/// assert_eq!(midpoint, Vec3 { x: 5, y: 15, z: 5 });
/// ```
///
/// # Panics
///
/// Panics in every build if `rhs` is zero. For signed integers it also panics
/// when dividing the minimum value by `-1`, for example `i32::MIN / -1`.
impl<T> Div<T> for Vec3<T>
where
    T: TryFrom<i64> + TryInto<usize> + Div<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Divides each component of `self` by `rhs`.
    ///
    /// - Returns a new `Vec3<T>` where:
    ///   - `x = self.x / rhs`
    ///   - `y = self.y / rhs`
    ///   - `z = self.z / rhs`
    fn div(self, rhs: T) -> Self::Output {
        Vec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        }
    }
}

/// Implements the `Mul` trait for multiplying a `Vec3<T>` by a number.
///
/// This multiplies all three components by the same value, for example to take `n`
/// steps at once with `position + direction * n`.
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Enables conversion from `i64`.
///   - `TryInto<usize>`: Supports casting to `usize`.
///   - `Mul<Output = T>`: Supports multiplication.
///   - `Debug`: Required for debug output.
///   - `Copy`: Required for copying values.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Multiplication
///
/// - `x` is multiplied by `rhs`
/// - `y` is multiplied by `rhs`
/// - `z` is multiplied by `rhs`
///
/// The number can go on either side: `2 * v` is the same as `v * 2`. The
/// left-hand form works for `i8`, `i16`, `i32`, `i64`, `isize` and their
/// unsigned versions.
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec3;
///
/// let position = Vec3 { x: 1, y: 2, z: 3 };
/// let direction = Vec3 { x: 0, y: -1, z: 2 };
/// let after_three_steps = position + direction * 3;
///
/// assert_eq!(after_three_steps, Vec3 { x: 1, y: -1, z: 9 });
/// assert_eq!(3 * direction, direction * 3);
/// ```
///
/// # Panics
///
/// Panics in debug builds if a component overflows.
impl<T> Mul<T> for Vec3<T>
where
    T: TryFrom<i64> + TryInto<usize> + Mul<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Multiplies each component of `self` by `rhs`.
    ///
    /// - Returns a new `Vec3<T>` where:
    ///   - `x = self.x * rhs`
    ///   - `y = self.y * rhs`
    ///   - `z = self.z * rhs`
    fn mul(self, rhs: T) -> Self::Output {
        Vec3 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

/// Implements the `Mul` trait for multiplying two `Vec3<T>` element-wise.
///
/// Each component of one vector is multiplied by the matching component of the
/// other, which is called the Hadamard product. It is not the dot product (see
/// `dot`) or the cross product (see `cross`).
///
/// # Generic Requirements
///
/// - `T` must implement the following traits:
///   - `TryFrom<i64>`: Enables conversion from `i64`.
///   - `TryInto<usize>`: Supports casting to `usize`.
///   - `Mul<Output = T>`: Supports multiplication.
///   - `Debug`: Required for debug output.
///   - `Copy`: Required for copying values.
///
/// - The associated error types for `TryFrom<i64>` and `TryInto<usize>` must also implement `Debug`.
///
/// # Element-Wise Multiplication
///
/// - `x` is multiplied by `other.x`
/// - `y` is multiplied by `other.y`
/// - `z` is multiplied by `other.z`
///
/// # Example
///
/// ```rust
/// use aoc_utils::vec::Vec3;
///
/// // Scale each axis by its own factor
/// let v = Vec3 { x: 1, y: 2, z: 3 };
/// let scale = Vec3 { x: 10, y: 100, z: -1 };
///
/// assert_eq!(v * scale, Vec3 { x: 10, y: 200, z: -3 });
/// ```
///
/// # Panics
///
/// Panics in debug builds if a component overflows.
impl<T> Mul for Vec3<T>
where
    T: TryFrom<i64> + TryInto<usize> + Mul<Output = T> + Debug + Copy,
    <T as TryFrom<i64>>::Error: Debug,
    <T as TryInto<usize>>::Error: Debug,
{
    type Output = Self;

    /// Multiplies `self` and `other` element-wise.
    ///
    /// - Returns a new `Vec3<T>` where:
    ///   - `x = self.x * other.x`
    ///   - `y = self.y * other.y`
    ///   - `z = self.z * other.z`
    fn mul(self, other: Self) -> Self::Output {
        Vec3 {
            x: self.x * other.x,
            y: self.y * other.y,
            z: self.z * other.z,
        }
    }
}

// Macros to implement From for multiple integer types
macro_rules! impl_from_tuple_for_vec2 {
    ($($from_type:ty),+) => {
        $(
            impl<T> From<($from_type, $from_type)> for Vec2<T>
            where
                T: TryFrom<i64> + TryInto<usize> + Debug,
                <T as TryFrom<i64>>::Error: Debug,
                <T as TryInto<usize>>::Error: Debug,
            {
                #[doc = concat!("Converts a tuple `(x, y)` of type `", stringify!($from_type), "` into a `Vec2<T>`.")]
                #[doc = ""]
                #[doc = "# Panics"]
                #[doc = ""]
                #[doc = "Panics if conversion from `i64` to `T` fails. For example:"]
                #[doc = "- If `T` is unsigned and `x` or `y` is negative."]
                #[doc = "- If `x` or `y` cannot fit into `T`."]
                #[doc = ""]
                #[doc = "# Examples"]
                #[doc = ""]
                #[doc = "```"]
                #[doc = "# use aoc_utils::vec::Vec2;"]
                #[doc = "let v: Vec2<i32> = (10_i32, -20_i32).into();"]
                #[doc = "assert_eq!(v.x, 10);"]
                #[doc = "assert_eq!(v.y, -20);"]
                #[doc = "```"]
                fn from((x, y): ($from_type, $from_type)) -> Self {
                    let x = x as i64;
                    let y = y as i64;

                    let x = T::try_from(x).expect("x should fit in the vector's component type");
                    let y = T::try_from(y).expect("y should fit in the vector's component type");
                    Vec2 { x, y }
                }
            }
        )+
    };
}

macro_rules! impl_from_tuple_for_vec3 {
    ($($from_type:ty),+) => {
        $(
            impl<T> From<($from_type, $from_type, $from_type)> for Vec3<T>
            where
                T: TryFrom<i64> + TryInto<usize> + Debug,
                <T as TryFrom<i64>>::Error: Debug,
                <T as TryInto<usize>>::Error: Debug,
            {
                #[doc = concat!("Converts a tuple `(x, y, z)` of type `", stringify!($from_type),"` into a `Vec3<T>`.")]
                #[doc = ""]
                #[doc = "# Panics"]
                #[doc = ""]
                #[doc = "Panics if conversion from `i64` to `T` fails. For example:"]
                #[doc = "- If `T` is unsigned and `x`, `y`, or `z` is negative."]
                #[doc = "- If `x`, `y`, or `z` cannot fit into `T`."]
                #[doc = ""]
                #[doc = "# Examples"]
                #[doc = ""]
                #[doc = "```"]
                #[doc = "# use aoc_utils::vec::Vec3;"]
                #[doc = "let v: Vec3<i64> = (10_i64, 20_i64, 30_i64).into();"]
                #[doc = "assert_eq!(v.x, 10);"]
                #[doc = "assert_eq!(v.y, 20);"]
                #[doc = "assert_eq!(v.z, 30);"]
                #[doc = "```"]
                fn from((x, y, z): ($from_type, $from_type, $from_type)) -> Self {
                    let x = x as i64;
                    let y = y as i64;
                    let z = z as i64;

                    let x = T::try_from(x).expect("x should fit in the vector's component type");
                    let y = T::try_from(y).expect("y should fit in the vector's component type");
                    let z = T::try_from(z).expect("z should fit in the vector's component type");
                    Vec3 { x, y, z }
                }
            }
        )+
    };
}

// Implement From for a variety of integral types
impl_from_tuple_for_vec2!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
impl_from_tuple_for_vec3!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

// Macro to implement `number * vector` for multiple integer types. Rust's
// orphan rule forbids a generic `impl<T> Mul<Vec2<T>> for T` (error E0210),
// since `T` could be any type, even one from another crate, so each number
// type gets its own impl.
macro_rules! impl_mul_vec_for_number {
    ($($number:ty),+) => {
        $(
            impl Mul<Vec2<$number>> for $number {
                type Output = Vec2<$number>;

                #[doc = concat!("Multiplies a `Vec2<", stringify!($number), ">` by a number on the left, so `2 * v` is the same as `v * 2`.")]
                #[doc = ""]
                #[doc = "# Panics"]
                #[doc = ""]
                #[doc = "Panics in debug builds if a component overflows."]
                #[doc = ""]
                #[doc = "# Examples"]
                #[doc = ""]
                #[doc = "```"]
                #[doc = "# use aoc_utils::vec::Vec2;"]
                #[doc = concat!("let v: Vec2<", stringify!($number), "> = Vec2 { x: 3, y: 4 };")]
                #[doc = "assert_eq!(2 * v, Vec2 { x: 6, y: 8 });"]
                #[doc = "```"]
                fn mul(self, rhs: Vec2<$number>) -> Self::Output {
                    rhs * self
                }
            }

            impl Mul<Vec3<$number>> for $number {
                type Output = Vec3<$number>;

                #[doc = concat!("Multiplies a `Vec3<", stringify!($number), ">` by a number on the left, so `2 * v` is the same as `v * 2`.")]
                #[doc = ""]
                #[doc = "# Panics"]
                #[doc = ""]
                #[doc = "Panics in debug builds if a component overflows."]
                #[doc = ""]
                #[doc = "# Examples"]
                #[doc = ""]
                #[doc = "```"]
                #[doc = "# use aoc_utils::vec::Vec3;"]
                #[doc = concat!("let v: Vec3<", stringify!($number), "> = Vec3 { x: 3, y: 4, z: 5 };")]
                #[doc = "assert_eq!(2 * v, Vec3 { x: 6, y: 8, z: 10 });"]
                #[doc = "```"]
                fn mul(self, rhs: Vec3<$number>) -> Self::Output {
                    rhs * self
                }
            }
        )+
    };
}

// Implement `number * vector` for a variety of integral types
impl_mul_vec_for_number!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

#[cfg(test)]
mod tests {
    use super::*;

    mod vec2_tests {
        use super::*;

        #[test]
        fn positive_i32_values() {
            let vec: Vec2<i32> = (10, 20).into();
            assert_eq!(vec, Vec2 { x: 10, y: 20 });
            assert_eq!(vec.i(), 20_usize);
            assert_eq!(vec.j(), 10_usize);
        }

        #[test]
        fn negative_i32_values() {
            let vec: Vec2<i32> = (-15, -25).into();
            assert_eq!(vec, Vec2 { x: -15, y: -25 });
        }

        #[test]
        fn positive_u32_values() {
            let vec: Vec2<u32> = (42, 100).into();
            assert_eq!(vec, Vec2 { x: 42, y: 100 });
            assert_eq!(vec.i(), 100_usize);
            assert_eq!(vec.j(), 42_usize);
        }

        #[test]
        #[should_panic(expected = "x should fit in the vector's component type")]
        fn negative_u32_values_panic() {
            let _vec: Vec2<u32> = (-5, 10).into();
        }

        #[test]
        #[should_panic(expected = "x should be non-negative to use as a column index")]
        fn usize_conversion_panic() {
            let _vec: Vec2<i32> = (-5, 10).into();
            _vec.j();
        }

        #[test]
        fn large_usize_values() {
            let vec: Vec2<usize> = (1_000_000, 2_000_000).into();
            assert_eq!(
                vec,
                Vec2 {
                    x: 1_000_000,
                    y: 2_000_000
                }
            );
            assert_eq!(vec.i(), 2_000_000_usize);
            assert_eq!(vec.j(), 1_000_000_usize);
        }

        // Add trait tests
        #[test]
        fn add_vec2() {
            let v1: Vec2<i32> = Vec2 { x: 10, y: 20 };
            let v2: Vec2<i32> = Vec2 { x: 5, y: 15 };
            let result = v1 + v2;
            assert_eq!(result, Vec2 { x: 15, y: 35 });
        }

        #[test]
        fn add_tuple_to_vec2() {
            let vec: Vec2<i32> = Vec2 { x: 10, y: 20 };
            let result = vec + (5, 15);
            assert_eq!(result, Vec2 { x: 15, y: 35 });
        }

        // Sub trait tests
        #[test]
        fn sub_vec2() {
            let v1: Vec2<i32> = Vec2 { x: 10, y: 20 };
            let v2: Vec2<i32> = Vec2 { x: 5, y: 15 };
            let result = v1 - v2;
            assert_eq!(result, Vec2 { x: 5, y: 5 });
        }

        #[test]
        fn sub_tuple_from_vec2() {
            let vec: Vec2<i32> = Vec2 { x: 10, y: 20 };
            let result = vec - (5, 15);
            assert_eq!(result, Vec2 { x: 5, y: 5 });
        }

        #[test]
        fn sub_vec2_below_zero() {
            let v1: Vec2<i32> = Vec2 { x: 3, y: 4 };
            let v2: Vec2<i32> = Vec2 { x: 5, y: 10 };
            let result = v1 - v2;
            assert_eq!(result, Vec2 { x: -2, y: -6 });
        }

        #[test]
        #[cfg(debug_assertions)]
        #[should_panic(expected = "attempt to subtract with overflow")]
        fn sub_vec2_unsigned_underflow_panic() {
            let v1: Vec2<u32> = Vec2 { x: 3, y: 4 };
            let v2: Vec2<u32> = Vec2 { x: 5, y: 0 };
            let _result = v1 - v2;
        }

        // Div trait tests
        #[test]
        fn div_vec2() {
            let v = Vec2 { x: 10, y: 20 };
            let result = v / 2;
            assert_eq!(result, Vec2 { x: 5, y: 10 });
        }

        #[test]
        fn div_vec2_rounds_toward_zero() {
            let v = Vec2 { x: 7, y: -7 };
            let result = v / 2;
            assert_eq!(result, Vec2 { x: 3, y: -3 });
        }

        #[test]
        #[should_panic(expected = "attempt to divide by zero")]
        fn div_vec2_by_zero_panic() {
            let v = Vec2 { x: 1, y: 1 };
            let _result = v / 0;
        }

        // Mul trait tests
        #[test]
        fn mul_vec2() {
            let v = Vec2 { x: 3, y: -4 };
            let result = v * 2;
            assert_eq!(result, Vec2 { x: 6, y: -8 });
        }

        #[test]
        fn mul_vec2_by_negative() {
            let v = Vec2 { x: 3, y: -4 };
            let result = v * -3;
            assert_eq!(result, Vec2 { x: -9, y: 12 });
        }

        #[test]
        fn mul_vec2_number_on_left() {
            let v = Vec2 { x: 3, y: -4 };
            assert_eq!(2 * v, Vec2 { x: 6, y: -8 });
            assert_eq!(2 * v, v * 2);
        }

        #[test]
        fn mul_vec2_number_on_left_unsigned() {
            let v: Vec2<u64> = Vec2 { x: 3, y: 4 };
            assert_eq!(2 * v, Vec2 { x: 6, y: 8 });
        }

        #[test]
        fn mul_vec2_element_wise() {
            let p = Vec2 { x: 3, y: -4 };
            let q = Vec2 { x: 2, y: 5 };
            assert_eq!(p * q, Vec2 { x: 6, y: -20 });
        }

        #[test]
        fn mul_vec2_element_wise_unsigned() {
            let p: Vec2<u64> = Vec2 { x: 3, y: 4 };
            let q = Vec2 { x: 2, y: 5 };
            assert_eq!(p * q, Vec2 { x: 6, y: 20 });
        }

        #[test]
        #[cfg(debug_assertions)]
        #[should_panic(expected = "attempt to multiply with overflow")]
        fn mul_vec2_element_wise_overflow_panic() {
            let p = Vec2 { x: i32::MAX, y: 1 };
            let q = Vec2 { x: 2, y: 1 };
            let _result = p * q;
        }

        #[test]
        #[cfg(debug_assertions)]
        #[should_panic(expected = "attempt to multiply with overflow")]
        fn mul_vec2_overflow_panic() {
            let v = Vec2 { x: i32::MAX, y: 0 };
            let _result = v * 2;
        }

        // dot, cross and rem_euclid tests
        #[test]
        fn dot_vec2() {
            let a = Vec2 { x: 3, y: -4 };
            let b = Vec2 { x: 2, y: 5 };
            assert_eq!(a.dot(b), -14);
        }

        #[test]
        fn dot_vec2_right_angle() {
            let a = Vec2 { x: 1, y: 2 };
            let b = Vec2 { x: -2, y: 1 };
            assert_eq!(a.dot(b), 0);
        }

        #[test]
        fn cross_vec2_turns() {
            let right = Vec2 { x: 1, y: 0 };
            let up = Vec2 { x: 0, y: 1 };
            assert_eq!(right.cross(up), 1);
            assert_eq!(up.cross(right), -1);
        }

        #[test]
        fn cross_vec2_parallel() {
            let a = Vec2 { x: 2, y: 4 };
            let b = Vec2 { x: 1, y: 2 };
            assert_eq!(a.cross(b), 0);
        }

        #[test]
        fn rem_euclid_vec2() {
            let v = Vec2 { x: -1, y: 7 };
            let size = Vec2 { x: 5, y: 5 };
            assert_eq!(v.rem_euclid(size), Vec2 { x: 4, y: 2 });
        }

        #[test]
        fn rem_euclid_vec2_inside() {
            let v = Vec2 { x: 3, y: 0 };
            let size = Vec2 { x: 5, y: 5 };
            assert_eq!(v.rem_euclid(size), Vec2 { x: 3, y: 0 });
        }

        #[test]
        fn rem_euclid_vec2_unsigned() {
            let v: Vec2<u32> = Vec2 { x: 7, y: 3 };
            let size = Vec2 { x: 5, y: 5 };
            assert_eq!(v.rem_euclid(size), Vec2 { x: 2, y: 3 });
        }

        #[test]
        #[should_panic(expected = "attempt to calculate the remainder with a divisor of zero")]
        fn rem_euclid_vec2_zero_size_panic() {
            let v = Vec2 { x: 1, y: 1 };
            let _result = v.rem_euclid(Vec2 { x: 0, y: 5 });
        }
    }

    mod vec3_tests {
        use super::*;

        #[test]
        fn positive_i32_values() {
            let vec: Vec3<i32> = (10, 20, 30).into();
            assert_eq!(
                vec,
                Vec3 {
                    x: 10,
                    y: 20,
                    z: 30
                }
            );
            assert_eq!(vec.i(), 20_usize);
            assert_eq!(vec.j(), 10_usize);
            assert_eq!(vec.k(), 30_usize);
        }

        #[test]
        fn negative_i32_values() {
            let vec: Vec3<i32> = (-15, -25, -35).into();
            assert_eq!(
                vec,
                Vec3 {
                    x: -15,
                    y: -25,
                    z: -35
                }
            );
        }

        #[test]
        #[should_panic(expected = "z should fit in the vector's component type")]
        fn out_of_range_panic() {
            let _vec: Vec3<i8> = (10, 20, 128).into(); // i8 can't hold 128
        }

        #[test]
        #[should_panic(expected = "z should be non-negative to use as a depth index")]
        fn usize_conversion_panic() {
            let _vec: Vec3<i32> = (10, 20, -128).into();
            _vec.k();
        }

        #[test]
        fn large_usize_values() {
            let vec: Vec3<usize> = (1_000_000, 2_000_000, 3_000_000).into();
            assert_eq!(
                vec,
                Vec3 {
                    x: 1_000_000,
                    y: 2_000_000,
                    z: 3_000_000
                }
            );
            assert_eq!(vec.i(), 2_000_000_usize);
            assert_eq!(vec.j(), 1_000_000_usize);
            assert_eq!(vec.k(), 3_000_000_usize);
        }

        #[test]
        fn from_i64_values() {
            let vec: Vec3<i64> = (10_i64, 20_i64, 30_i64).into();
            assert_eq!(
                vec,
                Vec3 {
                    x: 10,
                    y: 20,
                    z: 30
                }
            );
        }

        #[test]
        fn from_i32_values() {
            let vec: Vec3<i32> = (10_i32, -20_i32, 30_i32).into();
            assert_eq!(
                vec,
                Vec3 {
                    x: 10,
                    y: -20,
                    z: 30
                }
            );
        }

        #[test]
        fn from_u32_values() {
            let vec: Vec3<u32> = (42_u32, 84_u32, 168_u32).into();
            assert_eq!(
                vec,
                Vec3 {
                    x: 42,
                    y: 84,
                    z: 168
                }
            );
        }

        // Add trait tests
        #[test]
        fn add_vec3() {
            let v1: Vec3<i32> = Vec3 {
                x: 10,
                y: 20,
                z: 30,
            };
            let v2: Vec3<i32> = Vec3 { x: 5, y: 15, z: 25 };
            let result = v1 + v2;
            assert_eq!(
                result,
                Vec3 {
                    x: 15,
                    y: 35,
                    z: 55
                }
            );
        }

        #[test]
        fn add_tuple_to_vec3() {
            let vec: Vec3<i32> = Vec3 {
                x: 10,
                y: 20,
                z: 30,
            };
            let result = vec + (5, 15, 25);
            assert_eq!(
                result,
                Vec3 {
                    x: 15,
                    y: 35,
                    z: 55
                }
            );
        }

        // Sub trait tests
        #[test]
        fn sub_vec3() {
            let v1: Vec3<i32> = Vec3 {
                x: 10,
                y: 20,
                z: 30,
            };
            let v2: Vec3<i32> = Vec3 { x: 5, y: 15, z: 25 };
            let result = v1 - v2;
            assert_eq!(result, Vec3 { x: 5, y: 5, z: 5 });
        }

        #[test]
        fn sub_tuple_from_vec3() {
            let vec: Vec3<i32> = Vec3 {
                x: 10,
                y: 20,
                z: 30,
            };
            let result = vec - (5, 15, 25);
            assert_eq!(result, Vec3 { x: 5, y: 5, z: 5 });
        }

        #[test]
        fn sub_vec3_below_zero() {
            let v1: Vec3<i32> = Vec3 { x: 3, y: 4, z: 5 };
            let v2: Vec3<i32> = Vec3 { x: 5, y: 10, z: 20 };
            let result = v1 - v2;
            assert_eq!(
                result,
                Vec3 {
                    x: -2,
                    y: -6,
                    z: -15
                }
            );
        }

        #[test]
        #[cfg(debug_assertions)]
        #[should_panic(expected = "attempt to subtract with overflow")]
        fn sub_vec3_unsigned_underflow_panic() {
            let v1: Vec3<u32> = Vec3 { x: 3, y: 4, z: 5 };
            let v2: Vec3<u32> = Vec3 { x: 0, y: 0, z: 6 };
            let _result = v1 - v2;
        }

        // Div trait tests
        #[test]
        fn div_vec3() {
            let v = Vec3 {
                x: 10,
                y: 20,
                z: 30,
            };
            let result = v / 2;
            assert_eq!(result, Vec3 { x: 5, y: 10, z: 15 });
        }

        #[test]
        fn div_vec3_rounds_toward_zero() {
            let v = Vec3 { x: 7, y: -7, z: 1 };
            let result = v / 2;
            assert_eq!(result, Vec3 { x: 3, y: -3, z: 0 });
        }

        #[test]
        #[should_panic(expected = "attempt to divide by zero")]
        fn div_vec3_by_zero_panic() {
            let v = Vec3 { x: 1, y: 1, z: 1 };
            let _result = v / 0;
        }

        // Mul trait tests
        #[test]
        fn mul_vec3() {
            let v = Vec3 { x: 3, y: -4, z: 5 };
            let result = v * 2;
            assert_eq!(result, Vec3 { x: 6, y: -8, z: 10 });
        }

        #[test]
        fn mul_vec3_by_negative() {
            let v = Vec3 { x: 3, y: -4, z: 5 };
            let result = v * -3;
            assert_eq!(
                result,
                Vec3 {
                    x: -9,
                    y: 12,
                    z: -15
                }
            );
        }

        #[test]
        fn mul_vec3_number_on_left() {
            let v = Vec3 { x: 3, y: -4, z: 5 };
            assert_eq!(2 * v, Vec3 { x: 6, y: -8, z: 10 });
            assert_eq!(2 * v, v * 2);
        }

        #[test]
        fn mul_vec3_number_on_left_unsigned() {
            let v: Vec3<u64> = Vec3 { x: 3, y: 4, z: 5 };
            assert_eq!(2 * v, Vec3 { x: 6, y: 8, z: 10 });
        }

        #[test]
        fn mul_vec3_element_wise() {
            let p = Vec3 { x: 3, y: -4, z: 5 };
            let q = Vec3 { x: 2, y: 5, z: -1 };
            assert_eq!(
                p * q,
                Vec3 {
                    x: 6,
                    y: -20,
                    z: -5
                }
            );
        }

        #[test]
        fn mul_vec3_element_wise_unsigned() {
            let p: Vec3<u64> = Vec3 { x: 3, y: 4, z: 5 };
            let q = Vec3 { x: 2, y: 5, z: 1 };
            assert_eq!(p * q, Vec3 { x: 6, y: 20, z: 5 });
        }

        #[test]
        #[cfg(debug_assertions)]
        #[should_panic(expected = "attempt to multiply with overflow")]
        fn mul_vec3_element_wise_overflow_panic() {
            let p = Vec3 {
                x: i32::MAX,
                y: 1,
                z: 1,
            };
            let q = Vec3 { x: 2, y: 1, z: 1 };
            let _result = p * q;
        }

        #[test]
        #[cfg(debug_assertions)]
        #[should_panic(expected = "attempt to multiply with overflow")]
        fn mul_vec3_overflow_panic() {
            let v = Vec3 {
                x: i32::MAX,
                y: 0,
                z: 0,
            };
            let _result = v * 2;
        }

        // dot, cross and rem_euclid tests
        #[test]
        fn dot_vec3() {
            let a = Vec3 { x: 1, y: 2, z: 3 };
            let b = Vec3 { x: 4, y: -5, z: 6 };
            assert_eq!(a.dot(b), 12);
        }

        #[test]
        fn cross_vec3_axes() {
            let x = Vec3 { x: 1, y: 0, z: 0 };
            let y = Vec3 { x: 0, y: 1, z: 0 };
            assert_eq!(x.cross(y), Vec3 { x: 0, y: 0, z: 1 });
            assert_eq!(y.cross(x), Vec3 { x: 0, y: 0, z: -1 });
        }

        #[test]
        fn cross_vec3_right_angle_to_both() {
            let a = Vec3 { x: 1, y: 2, z: 3 };
            let b = Vec3 { x: 4, y: 5, z: 6 };
            let result = a.cross(b);
            assert_eq!(result, Vec3 { x: -3, y: 6, z: -3 });
            assert_eq!(result.dot(a), 0);
            assert_eq!(result.dot(b), 0);
        }

        #[test]
        fn cross_vec3_parallel() {
            let a = Vec3 { x: 1, y: 2, z: 3 };
            let b = Vec3 { x: 2, y: 4, z: 6 };
            assert_eq!(a.cross(b), Vec3 { x: 0, y: 0, z: 0 });
        }

        #[test]
        fn rem_euclid_vec3() {
            let v = Vec3 { x: -1, y: 7, z: 5 };
            let size = Vec3 { x: 5, y: 5, z: 5 };
            assert_eq!(v.rem_euclid(size), Vec3 { x: 4, y: 2, z: 0 });
        }

        #[test]
        #[should_panic(expected = "attempt to calculate the remainder with a divisor of zero")]
        fn rem_euclid_vec3_zero_size_panic() {
            let v = Vec3 { x: 1, y: 1, z: 1 };
            let _result = v.rem_euclid(Vec3 { x: 5, y: 0, z: 5 });
        }
    }
}
