/// assume (row, col)
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Direction(isize, isize);

impl Direction {
    pub const UP: Self = Direction(-1, 0);
    pub const DOWN: Self = Direction(1, 0);
    pub const LEFT: Self = Direction(0, -1);
    pub const RIGHT: Self = Direction(0, 1);

    pub fn turn_right(self) -> Self {
        Direction(self.1, -self.0)
    }
    pub fn turn_left(self) -> Self {
        Direction(-self.1, self.0)
    }
    pub fn turn_back(self) -> Self {
        Direction(-self.0, -self.1)
    }
    pub fn jump(self, n: usize) -> Self {
        if self.0 == 0 {
            Direction(0, self.1 * n as isize)
        } else {
            Direction(self.0 * n as isize, 0)
        }
    }
}
impl From<Direction> for (isize, isize) {
    fn from(value: Direction) -> (isize, isize) {
        (value.0, value.1)
    }
}
