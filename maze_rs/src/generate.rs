use crate::maze::Maze;

pub enum GenerateMethod {
    Spiral,
}

enum Direction {
    Down,
    Right,
    Up,
    Left,
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::Down,
        Direction::Right,
        Direction::Up,
        Direction::Left,
    ];

    pub fn next(&self) -> Self {
        match self {
            Self::Down => Self::Right,
            Self::Right => Self::Up,
            Self::Up => Self::Left,
            Self::Left => Self::Down,
        }
    }
}

impl<const R: usize, const C: usize> Maze<R, C> {
    // We can continue in the current direction until:
    // * We have reached the maze bound.
    // * The next-next cell in current direction is a wall.
    fn next_in_direction(
        &self,
        r: usize,
        c: usize,
        direction: &Direction,
    ) -> Option<(usize, usize)> {
        match direction {
            Direction::Down if self.is_within_bounds(r + 1, c) => Some((r + 1, c)),
            Direction::Right if self.is_within_bounds(r, c + 1) => Some((r, c + 1)),
            Direction::Up if r > 0 && self.is_within_bounds(r - 1, c) => Some((r - 1, c)),
            Direction::Left if c > 0 && self.is_within_bounds(r, c - 1) => Some((r, c - 1)),
            _ => None,
        }
    }
    fn can_continue_in_direction(&self, r: usize, c: usize, direction: &Direction) -> bool {
        if !self.is_within_bounds(r, c) {
            return false;
        }

        // Can we take one step in the next direction?
        let (r_next, c_next) = match self.next_in_direction(r, c, &direction) {
            Some((r_next, c_next)) if !self.is_wall(r_next, c_next) => (r_next, c_next),
            _ => return false,
        };

        // If we can, and the next coordinate is at a corner => true
        if self.is_at_corner(r_next, c_next) {
            return true;
        }

        // Can we take another step in the next direction?
        match self.next_in_direction(r_next, c_next, &direction) {
            Some((r_next_next, c_next_next)) if !self.is_wall(r_next_next, c_next_next) => true,
            _ => false,
        }
    }

    fn can_continue_in_any_direction(&self, r: usize, c: usize) -> bool {
        if !self.is_within_bounds(r, c) {
            return false;
        }

        Direction::ALL
            .iter()
            .any(|direction| self.can_continue_in_direction(r, c, direction))
    }
    /// There are loads of improvements here, but it works for now.
    ///
    /// Empties the maze and creates a spiral structure.
    ///
    /// ```text
    /// 0 0 0 0 0    1 0 1 1 1
    /// 0 0 0 0 0    1 0 1 0 1
    /// 0 0 0 0 0 -> 1 0 1 0 1
    /// 0 0 0 0 0    1 0 0 0 1
    /// 0 0 0 0 0    1 1 1 1 1
    /// ```
    ///
    /// ```text
    /// 0 0 0 0 0 0    1 0 1 1 1 1
    /// 0 0 0 0 0 0    1 0 1 0 0 1
    /// 0 0 0 0 0 0 -> 1 0 1 1 0 1
    /// 0 0 0 0 0 0    1 0 0 0 0 1
    /// 0 0 0 0 0 0    1 1 1 1 1 1
    /// ```
    fn generate_spiral(&mut self) {
        if R <= 2 || C <= 2 {
            return;
        }

        self.reset();

        let mut r = 0usize;
        let mut c = 0usize;
        let mut direction = Direction::Down;

        // rework this, more clean to return the Option<Direction> that
        // is possible to continue in and mutate from there.
        //
        // Break if None is returned.
        loop {
            if !self.can_continue_in_any_direction(r, c) {
                break;
            }

            match direction {
                Direction::Down => {
                    while self.can_continue_in_direction(r, c, &direction) {
                        self.set_as_wall(r, c);
                        r += 1;
                    }

                    self.set_as_wall(r, c);
                    direction = direction.next();
                }
                Direction::Right => {
                    while self.can_continue_in_direction(r, c, &direction) {
                        self.set_as_wall(r, c);
                        c += 1;
                    }

                    self.set_as_wall(r, c);
                    direction = direction.next();
                }
                Direction::Up => {
                    while self.can_continue_in_direction(r, c, &direction) {
                        self.set_as_wall(r, c);
                        r -= 1;
                    }

                    self.set_as_wall(r, c);
                    direction = direction.next();
                }
                Direction::Left => {
                    while self.can_continue_in_direction(r, c, &direction) {
                        self.set_as_wall(r, c);
                        c -= 1;
                    }

                    self.set_as_wall(r, c);
                    direction = direction.next();
                }
            }
        }
    }

    pub fn generate(&mut self, method: GenerateMethod) {
        match method {
            GenerateMethod::Spiral => self.generate_spiral(),
        }
    }
}

#[cfg(test)]
pub mod test {
    use super::*;

    #[test]
    fn test_can_continue_in_direction() {
        // 0 0 0
        // 0 0 0
        // 0 0 0
        let mut maze: Maze<3, 3> = Maze::empty();

        // 1 0 0
        // 1 0 0
        // 1 0 0
        maze.set_as_wall(0, 0);
        maze.set_as_wall(1, 0);
        maze.set_as_wall(2, 0);

        // 1 0 0
        // 1 0 0
        // x 0 0
        assert!(!maze.can_continue_in_direction(2, 0, &Direction::Down));
        assert!(!maze.can_continue_in_direction(2, 0, &Direction::Left));
        assert!(!maze.can_continue_in_direction(2, 0, &Direction::Up));
        assert!(maze.can_continue_in_direction(2, 0, &Direction::Right));

        // 1 0 1
        // 1 0 1
        // 1 1 1
        maze.set_as_wall(2, 1);
        maze.set_as_wall(2, 2);
        maze.set_as_wall(1, 2);
        maze.set_as_wall(0, 2);

        assert!(!maze.can_continue_in_direction(0, 2, &Direction::Down));
        assert!(!maze.can_continue_in_direction(0, 2, &Direction::Left));
        assert!(!maze.can_continue_in_direction(0, 2, &Direction::Up));
        assert!(!maze.can_continue_in_direction(0, 2, &Direction::Right));
    }

    #[test]
    fn test_generate_spiral_4x4() {
        let mut maze: Maze<4, 4> = Maze::empty();
        maze.generate(GenerateMethod::Spiral);

        let expected = Maze::new([
            [true, false, true, true],
            [true, false, true, true],
            [true, false, false, true],
            [true, true, true, true],
        ]);

        assert_eq!(maze, expected);
    }

    #[test]
    fn test_generate_spiral_6x6() {
        let mut maze: Maze<6, 6> = Maze::empty();
        maze.generate(GenerateMethod::Spiral);

        let expected = Maze::new([
            [true, false, true, true, true, true],
            [true, false, true, false, false, true],
            [true, false, true, true, false, true],
            [true, false, true, true, false, true],
            [true, false, false, false, false, true],
            [true, true, true, true, true, true],
        ]);

        assert_eq!(maze, expected);
    }
}
