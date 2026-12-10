use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Grid {
    inner: Vec<char>,
    pub width: usize,
    pub height: usize,
}

impl std::fmt::Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for j in 0..self.height {
            for i in 0..self.width {
                write!(f, "{}", self.inner[i + j * self.width])?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
pub const NORTH: usize = 0;
pub const EAST: usize = 1;
pub const SOUTH: usize = 2;
pub const WEST: usize = 3;

impl Grid {
    #[must_use]
    pub fn orthogonal(pos: (isize, isize)) -> [(isize, isize); 4] {
        [
            (pos.0, pos.1 - 1), //N
            (pos.0 + 1, pos.1), //E
            (pos.0, pos.1 + 1), //S
            (pos.0 - 1, pos.1), //W
        ]
    }

    #[must_use]
    pub fn adjacent(pos: (isize, isize)) -> [(isize, isize); 8] {
        [
            (pos.0, pos.1 - 1),     //N
            (pos.0 + 1, pos.1 - 1), //NE
            (pos.0 + 1, pos.1),     //E
            (pos.0 + 1, pos.1 + 1), //SE
            (pos.0, pos.1 + 1),     //S
            (pos.0 - 1, pos.1 + 1), //SW
            (pos.0 - 1, pos.1),     //W
            (pos.0 - 1, pos.1 - 1), //SW
        ]
    }

    #[must_use]
    /// Takes a grid in text form, of constant width and height.
    /// The width and height must fit in an `isize`, and the grid
    /// must be a consistent width. Violating these constraints
    /// may result in unexpected behaviour
    ///
    /// # Panics
    ///
    /// Will panic if input's first line is blank
    pub fn parse_str(input: &str) -> Self {
        let mut lines = input.lines().peekable();
        let width = lines
            .peek()
            .expect("attempted to construct grid with empty string")
            .len();
        let inner: Vec<char> = lines.flat_map(|l| l.chars()).collect();
        let height = inner.len() / width;
        Self {
            inner,
            width,
            height,
        }
    }

    #[must_use]
    pub fn coords_to_index(&self, pos: (isize, isize)) -> Option<usize> {
        let (x, y): (usize, usize) = (pos.0.try_into().ok()?, pos.1.try_into().ok()?);
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(x + y * self.width)
    }

    #[must_use]
    pub fn get(&self, pos: (isize, isize)) -> Option<&char> {
        self.inner.get(self.coords_to_index(pos)?)
    }

    #[must_use]
    pub fn get_mut(&mut self, pos: (isize, isize)) -> Option<&mut char> {
        let index = self.coords_to_index(pos)?;
        self.inner.get_mut(index)
    }

    pub fn set(&mut self, pos: (isize, isize), value: char) -> Option<()> {
        self.get_mut(pos).map(|item| *item = value)
    }

    #[allow(clippy::cast_possible_wrap)]
    pub fn positions(&self) -> impl Iterator<Item = (isize, isize)> + use<> {
        (0..self.width as isize).cartesian_product(0..self.height as isize)
    }

    /// # Panics
    /// This function cannot panic, since `self.positions()` always gives indexes in range
    pub fn enumerate(&self) -> impl Iterator<Item = (&char, (isize, isize))> {
        self.positions()
            .map(|(x, y)| (self.get((x, y)).unwrap(), (x, y)))
    }
}

/// Returns the opposite direction from N,E,S,W.
///
/// # Panics
///
/// Panics if passed usize is outside the range 0..4
#[must_use]
pub fn opposite_dir(dir: usize) -> usize {
    match dir {
        NORTH => SOUTH,
        EAST => WEST,
        SOUTH => NORTH,
        WEST => EAST,
        _ => panic!("invalid dir passed to opposite_dir"),
    }
}
