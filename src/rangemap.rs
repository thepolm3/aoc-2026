use std::{
    iter::Inspect,
    ops::{Add, AddAssign},
};

#[derive(Debug, PartialEq, Hash, Default, Clone, Copy)]
pub struct SimpleRange {
    start: Option<i128>,
    end: Option<i128>,
}
impl std::fmt::Display for SimpleRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.start, self.end) {
            (None, None) => write!(f, "(...)"),
            (None, Some(x)) => write!(f, "(..{x})"),
            (Some(x), None) => write!(f, "[{x}..)"),
            (Some(x), Some(y)) => write!(f, "[{x}, {y})"),
        }
    }
}

impl PartialOrd for SimpleRange {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        use core::cmp::Ordering::{Equal, Greater, Less};
        if self.start > other.start {
            return match other.partial_cmp(self) {
                Some(Greater) => Some(Less),
                Some(Equal) => Some(Equal),
                Some(Less) => Some(Greater),
                None => None,
            };
        }
        //if other.start is None then it contains the entire range
        if other.start.is_some() && self.end <= other.start {
            return Some(Less);
        }
        if self.start == other.start && self.end == other.end {
            return Some(Equal);
        }
        None
    }
}

impl SimpleRange {
    #[must_use]
    pub fn from_options(start: Option<i128>, end: Option<i128>) -> Self {
        Self { start, end }
    }
    #[must_use]
    pub fn from_ends(start: i128, end: i128) -> Self {
        Self::from_options(Some(start), Some(end))
    }

    #[must_use]
    pub fn from_end(end: i128) -> Self {
        Self::from_options(None, Some(end))
    }

    #[must_use]
    pub fn from_start(start: i128) -> Self {
        Self::from_options(Some(start), None)
    }

    #[must_use]
    pub fn new() -> Self {
        Self::from_options(None, None)
    }

    #[must_use]
    pub fn contains(&self, test: i128) -> bool {
        self.start.is_none_or(|v| test >= v) && self.end.is_none_or(|v| test < v)
    }

    #[must_use]
    pub fn offset(&self, item: i128) -> Option<i128> {
        self.contains(item)
            .then(|| {
                self.start
                    .map(|start| item - start)
                    .or(self.end.map(|end| item - end))
            })
            .flatten()
    }

    #[must_use]
    /// # Panics
    /// panics if the offset is negative and the end is none, or positive and the start point is none
    pub fn at_offset(self, offset: i128) -> i128 {
        //fix for -0
        if offset == 0
            && self.start.is_none()
            && let Some(e) = self.end
        {
            return e;
        }
        match (offset >= 0, self.start, self.end) {
            (true, Some(x), _) | (false, _, Some(x)) => x + offset,
            _ => panic!("invalid offset for range"),
        }
    }

    #[must_use]
    pub fn split_at(self, at: i128) -> Option<[Self; 2]> {
        self.contains(at).then(|| match (self.start, self.end) {
            (None, None) => [Self::from_end(at), Self::from_start(at)],
            (Some(x), _) | (None, Some(x)) => Self::split_at_offset_unchecked(self, at - x),
        })
    }
    #[must_use]
    //positive offset splits from start, reversed splits from end
    pub fn split_at_offset_unchecked(self, offset: i128) -> [Self; 2] {
        if offset >= 0 {
            [
                Self {
                    start: self.start,
                    end: self.start.map(|start| start + offset),
                },
                Self {
                    start: self.start.map(|start| start + offset),
                    end: self.end,
                },
            ]
        } else {
            [
                Self {
                    start: self.start,
                    end: self.end.map(|end| end + offset),
                },
                Self {
                    start: self.end.map(|end| end + offset),
                    end: self.end,
                },
            ]
        }
    }

    #[must_use]
    pub fn disjoint(&self, other: &Self) -> bool {
        self.partial_cmp(other).is_some()
    }
}

impl Add<i128> for SimpleRange {
    type Output = Self;

    fn add(self, rhs: i128) -> Self::Output {
        Self {
            start: self.start.map(|start| start + rhs),
            end: self.end.map(|end| end + rhs),
        }
    }
}

impl AddAssign<i128> for SimpleRange {
    fn add_assign(&mut self, rhs: i128) {
        self.start = self.start.map(|start| start + rhs);
        self.end = self.end.map(|end| end + rhs);
    }
}

#[derive(Debug, PartialEq, Hash)]
pub struct RangeMap {
    domain: Vec<SimpleRange>,
    range: Vec<(bool, SimpleRange)>,
}
impl Default for RangeMap {
    fn default() -> Self {
        Self::new()
    }
}
impl RangeMap {
    #[must_use]
    pub fn new() -> Self {
        Self {
            domain: vec![SimpleRange::from_end(0), SimpleRange::from_start(0)],
            range: vec![
                (false, SimpleRange::from_end(0)),
                (false, SimpleRange::from_start(0)),
            ],
        }
    }

    pub fn simple_add(reversed: bool, range: &mut SimpleRange, val: i128) {
        *range += if reversed { -val } else { val };
    }

    pub fn simple_negate(reversed: &mut bool, range: &mut SimpleRange) {
        *reversed = !*reversed;
        (range.start, range.end) = (range.end.map(|end| -end), range.start.map(|start| -start));
    }

    pub fn add_range(&mut self, val: i128) {
        for (reversed, range) in &mut self.range {
            Self::simple_add(*reversed, range, val);
        }
    }

    pub fn negate_range(&mut self) {
        for (reversed, range) in &mut self.range {
            Self::simple_negate(reversed, range);
        }
    }

    pub fn split_at(&mut self, at: i128) {
        let mut index_and_offset = Vec::new();
        for (i, (reversed, range)) in self.range.iter().enumerate() {
            if range.contains(at) {
                index_and_offset.push((
                    i,
                    match (*reversed, range.start, range.end) {
                        (_, None, None) => 0,
                        (false, Some(start), _) | (true, _, Some(start)) => at - start,
                        (false, None, Some(end)) | (true, Some(end), None) => end - at,
                    },
                ));
            }
        }
        for (index, offset) in index_and_offset.into_iter().rev() {
            //this is safe and will keep the vectors in sync, since we swap remove at the same place
            //and we do it from the back
            let domain = self.domain.swap_remove(index);
            let (reversed, range) = self.range.swap_remove(index);

            self.domain.extend(domain.split_at_offset_unchecked(offset));
            self.range.extend(
                range
                    .split_at_offset_unchecked(offset)
                    .map(|range| (reversed, range)),
            );
        }
    }

    pub fn map_range_greater_or_equal<F>(&mut self, than: i128, mut f: F)
    where
        F: FnMut(&mut bool, &mut SimpleRange),
    {
        self.split_at(than);
        for (reversed, range) in &mut self.range {
            if range.start >= Some(than) && (range.start.is_some() || !*reversed) {
                f(reversed, range);
            }
        }
    }
    pub fn map_range_greater<F>(&mut self, than: i128, f: F)
    where
        F: FnMut(&mut bool, &mut SimpleRange),
    {
        self.map_range_greater_or_equal(than + 1, f);
    }
    pub fn map_range_smaller<F>(&mut self, than: i128, mut f: F)
    where
        F: FnMut(&mut bool, &mut SimpleRange),
    {
        self.split_at(than);
        for (reversed, range) in &mut self.range {
            if range.end <= Some(than) && (range.end.is_some() || *reversed) {
                f(reversed, range);
            }
        }
    }
    pub fn map_range_smaller_or_equal<F>(&mut self, than: i128, f: F)
    where
        F: FnMut(&mut bool, &mut SimpleRange),
    {
        self.map_range_smaller(than + 1, f);
    }

    /// # Panics
    /// panics if from isn't in the rangemap
    #[must_use]
    pub fn map(&self, from: i128) -> i128 {
        let (index, offset) = self
            .domain
            .iter()
            .enumerate()
            .find_map(|(i, domain)| domain.offset(from).map(|offset| (i, offset)))
            .expect("No range matching value!");

        let (reversed, range) = self.range[index];
        range.at_offset(if reversed { -1 } else { 1 } * offset)
    }
}
