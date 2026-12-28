use anyhow::{Result, anyhow};
/// A matrix can be represented as a const size array of arrays.
///
/// For example, a matrix with num_rows = 2 and num_cols = 3
/// ```
///     [1, 2, 3]
///     [1, 2, 3]
/// ```
#[derive(Debug, PartialEq)]
pub struct Matrix<const R: usize, const C: usize> {
    data: [[i32; C]; R],
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    pub fn new(data: [[i32; C]; R]) -> Self {
        Self { data }
    }

    fn num_cols_cls() -> usize {
        C
    }

    pub fn num_cols(&self) -> usize {
        Self::num_cols_cls()
    }

    fn num_rows_cls() -> usize {
        R
    }

    pub fn num_rows(&self) -> usize {
        Self::num_rows_cls()
    }

    fn num_elements_cls() -> usize {
        C * R
    }

    pub fn num_elements(&self) -> usize {
        Self::num_elements_cls()
    }

    pub fn get(&self, r: usize, c: usize) -> Option<i32> {
        if r >= self.num_rows() || self.num_cols() >= C {
            return None;
        }

        Some(self.data[r][c])
    }

    /// Update the value at index (r, c) and return the old value.
    pub fn set(&mut self, r: usize, c: usize, val: i32) -> Option<i32> {
        let old = match self.get(r, c) {
            Some(val) => val,
            None => return None,
        };

        self.data[r][c] = val;

        Some(old)
    }

    pub fn default() -> Self {
        Self { data: [[0; C]; R] }
    }

    /// Apply a specific transform to every element
    /// in the matrix by mutating in-place.
    pub fn apply<F>(&mut self, f: F)
    where
        F: Fn(i32) -> i32,
    {
        for r in 0..self.num_rows() {
            for c in 0..self.num_cols() {
                self.data[r][c] = f(self.data[r][c]);
            }
        }
    }

    /// Set every element that does not fulfil
    /// the provided condition to `0` by mutating in-place
    pub fn keep<F>(&mut self, f: F)
    where
        F: Fn(i32) -> bool,
    {
        for r in 0..self.num_rows() {
            for c in 0..self.num_cols() {
                if !f(self.data[r][c]) {
                    self.data[r][c] = 0;
                }
            }
        }
    }

    /// Does not seem like stable rust supports returning a type
    /// like `[i32; C * R]`. In the meantime, we'll go with a Vec.
    pub fn flat_vec(&self) -> Vec<i32> {
        self.data.iter().flatten().map(|i| *i).collect()
    }

    pub fn tri(&self) -> Option<Self> {
        if C != R {
            return None;
        }
        let mut m = Self::default();

        for r in 0..R {
            for c in 0..C {
                if r >= c {
                    m.data[r][c] = self.data[r][c]
                }
            }
        }

        Some(m)
    }

    /// Create a new matrix, keeping only the elements
    /// on the diagnoal, set every other element to 0.
    /// Only applies to square matrices.
    ///
    /// Example:
    /// ```
    /// [1, 2, 3]     [1, 0, 0]
    /// [1, 2, 3] ->  [0, 2, 0]
    /// [1, 2, 3]     [0, 0, 3]
    /// ```
    pub fn diag(&self) -> Option<Self> {
        if C != R {
            return None;
        }
        let mut m = Self::default();

        for r in 0..R {
            for c in 0..C {
                if r == c {
                    m.data[r][c] = self.data[r][c]
                }
            }
        }

        Some(m)
    }

    /// Converts a flat vec into a `Matrix<R, C>` instance.
    /// Requires that `v.len() == C * V`
    pub fn from_vec(v: Vec<i32>) -> Result<Self> {
        if v.len() != Self::num_elements_cls() {
            return Err(anyhow!(
                "invalid length of vec {}. Must be {}",
                v.len(),
                Self::num_elements_cls()
            ));
        }

        let mut m = Self::default();

        //
        let mut r = 0;
        let mut c;

        for (i, val) in v.iter().enumerate() {
            c = i % Self::num_cols_cls();

            if i >= Self::num_cols_cls() && c == 0 {
                r += 1
            }

            m.data[r][c] = *val;
        }

        Ok(m)
    }

    /// Transposing a Matrix means converting
    /// a Matrix<R, C> -> Matrix<C, R>.
    ///
    /// For example:
    ///```
    /// [1, 2, 3]      [1, 1]
    /// [1, 2, 3] -->  [2, 2]
    ///                [3, 3]
    ///```
    /// there is probably some super efficient
    /// way to do this, but we'll ignore this for now.
    pub fn transpose(&self) -> Matrix<C, R> {
        let mut transposed: Matrix<C, R> = Matrix::default();

        for c in 0..self.num_cols() {
            // current column
            for r in 0..self.num_rows() {
                transposed.data[c][r] = self.data[r][c]
            }
        }

        transposed
    }
}

#[cfg(test)]
pub mod test {
    use super::*;
    use rstest::*;

    #[test]
    fn test_matrix_default() {
        let m: Matrix<2, 2> = Matrix::default();

        assert_eq!(m.num_rows(), 2);
        assert_eq!(m.num_cols(), 2);
        assert_eq!(m.num_elements(), 4);
        assert_eq!(m.data, [[0, 0], [0, 0]]);
    }

    #[test]
    fn test_matrix_new() {
        let data = [[1, 2, 3], [1, 2, 3]];
        let m = Matrix::new(data.clone());

        assert_eq!(m.num_rows(), 2);
        assert_eq!(m.num_cols(), 3);
        assert_eq!(m.num_elements(), 6);
        assert_eq!(m.data, data);
    }

    #[test]
    fn test_matrix_apply() {
        let data = [[1, 2, 3], [1, 2, 3]];
        let mut m = Matrix::new(data);

        // addition
        m.apply(|i: i32| i + 10);
        assert_eq!(m.data, [[11, 12, 13], [11, 12, 13]]);

        // subtraction
        m.apply(|i: i32| i - 20);
        assert_eq!(m.data, [[-9, -8, -7], [-9, -8, -7]]);

        // absolute value
        m.apply(|i: i32| i.abs());
        assert_eq!(m.data, [[9, 8, 7], [9, 8, 7]]);
    }

    #[test]
    fn test_matrix_flatten() {
        let data = [[1, 2, 3], [1, 2, 3]];
        let m = Matrix::new(data);

        assert_eq!(m.flat_vec(), vec![1, 2, 3, 1, 2, 3]);
    }

    #[test]
    fn test_matrix_tri() {
        let data = [[1, 2, 3], [1, 2, 3], [1, 2, 3]];
        let m = Matrix::new(data);

        let expected = Some(Matrix::new([[1, 0, 0], [1, 2, 0], [1, 2, 3]]));

        assert_eq!(m.tri(), expected);
    }

    #[rstest]
    #[case(vec![1, 2, 1, 2], Matrix { data: [[1, 2], [1, 2]] })]
    #[case(vec![1, 2, 3, 4], Matrix { data: [[1, 2], [3, 4]] })]
    fn test_matrix_from_vec_2x2(#[case] v: Vec<i32>, #[case] expected: Matrix<2, 2>) {
        let m = Matrix::from_vec(v).expect("failed to convert vec to matrix");
        assert_eq!(m, expected);
    }

    #[rstest]
    #[case(
        vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        Matrix { data: [[1, 2, 3], [4, 5, 6], [7, 8, 9], [10, 11, 12], [13, 14, 15]] })]
    fn test_matrix_from_vec_5x3(#[case] v: Vec<i32>, #[case] expected: Matrix<5, 3>) {
        let m = Matrix::from_vec(v).expect("failed to convert vec to matrix");
        assert_eq!(m, expected);
    }

    #[test]
    fn test_matrix_transpose_1x3() {
        let data = [[1, 2, 3]];
        let m = Matrix::new(data);

        let expected = Matrix::new([[1], [2], [3]]);
        assert_eq!(m.transpose(), expected);
    }

    #[test]
    fn test_matrix_transpose_2x3() {
        let data = [[1, 2, 3], [1, 2, 3]];
        let m = Matrix::new(data);

        let expected = Matrix::new([[1, 1], [2, 2], [3, 3]]);
        assert_eq!(m.transpose(), expected);
    }

    #[test]
    fn test_matrix_transpose_3x3() {
        let data = [[1, 2, 3], [1, 2, 3], [1, 2, 3]];
        let m = Matrix::new(data);

        let expected = Matrix::new([[1, 1, 1], [2, 2, 2], [3, 3, 3]]);
        assert_eq!(m.transpose(), expected);
    }
}
