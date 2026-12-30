use arrayvec::ArrayVec;
use rand::{rng, seq::IteratorRandom};
use std::fmt::Display;

#[derive(Debug, PartialEq)]
pub struct Maze<const R: usize, const C: usize> {
    data: [[bool; C]; R],
}

impl<const R: usize, const C: usize> Display for Maze<R, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s: String = self
            .data
            .iter()
            .map(|row| {
                let row_str: String = row.iter().map(|b| format!("{} ", *b as u8)).collect();
                format!("{}\n", row_str)
            })
            .collect();

        write!(f, "{s}")
    }
}

impl<const R: usize, const C: usize> Maze<R, C> {
    pub fn empty() -> Self {
        Self {
            data: [[false; C]; R],
        }
    }

    pub fn reset(&mut self) {
        self.data = [[false; C]; R]
    }

    pub fn new(data: [[bool; C]; R]) -> Self {
        Self { data }
    }

    pub fn num_rows(&self) -> usize {
        R
    }

    pub fn num_cols(&self) -> usize {
        C
    }

    pub fn is_within_bounds(&self, r: usize, c: usize) -> bool {
        r < R && c < C
    }

    pub fn is_wall(&self, r: usize, c: usize) -> bool {
        self.is_within_bounds(r, c) && self.data[r][c]
    }

    pub fn is_path(&self, r: usize, c: usize) -> bool {
        self.is_within_bounds(r, c) && !self.data[r][c]
    }

    pub fn toggle(&mut self, r: usize, c: usize) {
        if self.is_within_bounds(r, c) {
            self.data[r][c].toggle();
        }
    }

    pub fn set_as_path(&mut self, r: usize, c: usize) {
        if self.is_within_bounds(r, c) {
            self.data[r][c] = false;
        }
    }

    pub fn set_as_wall(&mut self, r: usize, c: usize) {
        if self.is_within_bounds(r, c) {
            self.data[r][c] = true;
        }
    }

    pub fn is_at_bound(&self, r: usize, c: usize) -> bool {
        r == 0 || r == R - 1 || c == 0 || c == C - 1
    }

    pub fn is_at_corner(&self, r: usize, c: usize) -> bool {
        (r == 0 && c == 0)
            || (r == R - 1 && c == C - 1)
            || (r == 0 && c == C - 1)
            || (r == R - 1 && c == 0)
    }

    /// Returns the coordinates of the surrounding non-wall neighbors.
    pub fn neighbors(&self, r: usize, c: usize) -> ArrayVec<(usize, usize), 4> {
        let mut n: ArrayVec<(usize, usize), 4> = ArrayVec::new();

        if !self.is_path(r, c) {
            return n;
        }

        // -->
        if self.is_within_bounds(r, c + 1) && !self.is_wall(r, c + 1) {
            n.push((r, c + 1));
        }

        // |
        // v
        if self.is_within_bounds(r + 1, c) && !self.is_wall(r, c + 1) {
            n.push((r + 1, c));
        }

        // <--
        if c > 0 && self.is_within_bounds(r, c - 1) && !self.is_wall(r, c + 1) {
            n.push((r, c - 1));
        }

        // ^
        // |
        if r > 0 && self.is_within_bounds(r - 1, c) && !self.is_wall(r, c + 1) {
            n.push((r - 1, c));
        }

        n
    }

    pub fn random_start_and_end(&self) -> ((usize, usize), (usize, usize)) {
        let mut v = Vec::with_capacity(R * C);

        for r in 0..R {
            for c in 0..C {
                if self.is_path(r, c) {
                    v.push((r, c));
                }
            }
        }

        let mut rng = rng();
        let indices = (0..v.len()).sample(&mut rng, 2);

        (v[indices[0]], v[indices[1]])
    }
}

#[cfg(test)]
pub mod test {
    use super::*;

    #[test]
    fn test_is_within_bounds() {
        let maze: Maze<3, 3> = Maze::empty();

        for r in 0..3 {
            for c in 0..3 {
                assert!(maze.is_within_bounds(r, c));
            }
        }

        assert!(!maze.is_within_bounds(0, 3));
        assert!(!maze.is_within_bounds(3, 0));
        assert!(!maze.is_within_bounds(3, 3));

        assert!(!maze.is_within_bounds(0, 4));
        assert!(!maze.is_within_bounds(4, 0));
        assert!(!maze.is_within_bounds(4, 4));
    }

    #[test]
    fn test_neighbors() {
        // 0 0 0
        // 0 0 0
        // 0 0 0
        let maze: Maze<3, 3> = Maze::empty();

        // x n 0
        // n 0 0
        // 0 0 0
        let neighbors = maze.neighbors(0, 0);
        assert_eq!(neighbors.len(), 2);
        assert_eq!(&neighbors[..], &[(0, 1), (1, 0)]);

        // 0 n 0
        // n x n
        // 0 n 0
        let neighbors = maze.neighbors(1, 1);
        assert_eq!(neighbors.len(), 4);
        assert_eq!(&neighbors[..], &[(1, 2), (2, 1), (1, 0), (0, 1)]);

        // 0 0 0
        // 0 0 n
        // 0 n x
        let neighbors = maze.neighbors(2, 2);
        assert_eq!(neighbors.len(), 2);
        assert_eq!(&neighbors[..], &[(2, 1), (1, 2)]);
    }

    #[test]
    fn test_walls() {
        // 0 0 0
        // 0 0 0
        // 0 0 0
        let mut maze: Maze<3, 3> = Maze::empty();

        // 1 0 0
        // 0 0 0
        // 0 0 0
        maze.set_as_wall(0, 0);
        assert!(maze.is_wall(0, 0));
        assert!(!maze.is_path(0, 0));

        maze.set_as_path(0, 0);
        assert!(!maze.is_wall(0, 0));
        assert!(maze.is_path(0, 0));
    }

    #[test]
    fn test_is_at_bound() {
        // 0 0 0 0 0
        // 0 0 0 0 0
        // 0 0 0 0 0
        // 0 0 0 0 0
        // 0 0 0 0 0
        let maze: Maze<5, 5> = Maze::empty();

        // x x x x x
        // x 0 0 0 x
        // x 0 0 0 x
        // x 0 0 0 x
        // x x x x x
        for r in 0..maze.num_rows() {
            for c in 0..maze.num_cols() {
                if r == 0 || c == 0 || r == maze.num_rows() - 1 || c == maze.num_cols() - 1 {
                    assert!(maze.is_at_bound(r, c))
                } else {
                    assert!(!maze.is_at_bound(r, c))
                }
            }
        }
    }
}
