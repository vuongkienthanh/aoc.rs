#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point(pub isize, pub isize);
pub type Direction = Point;
pub type IVec2D = Point;

impl std::ops::Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Point(self.0 + rhs.0, self.1 + rhs.1)
    }
}
impl std::ops::Sub for Point {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Point(self.0 - rhs.0, self.1 - rhs.1)
    }
}
impl std::ops::Mul<isize> for Point {
    type Output = Self;
    fn mul(self, rhs: isize) -> Self {
        Point(self.0 * rhs, self.1 * rhs)
    }
}
impl std::ops::Div<isize> for Point {
    type Output = Self;
    fn div(self, rhs: isize) -> Self {
        Point(self.0 / rhs, self.1 / rhs)
    }
}
impl std::ops::AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
        self.1 += rhs.1;
    }
}
impl std::ops::SubAssign for Point {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
        self.1 -= rhs.1;
    }
}
impl std::ops::MulAssign<isize> for Point {
    fn mul_assign(&mut self, rhs: isize) {
        self.0 *= rhs;
        self.1 *= rhs;
    }
}
impl std::ops::DivAssign<isize> for Point {
    fn div_assign(&mut self, rhs: isize) {
        self.0 /= rhs;
        self.1 /= rhs;
    }
}
impl std::ops::Neg for Point {
    type Output = Self;
    fn neg(self) -> Self {
        Point(-self.0, -self.1)
    }
}
impl From<(isize, isize)> for Point {
    fn from((a, b): (isize, isize)) -> Self {
        Point(a, b)
    }
}
impl From<Point> for (isize, isize) {
    fn from(p: Point) -> (isize, isize) {
        (p.0, p.1)
    }
}

impl Point {
    pub const UP: Self = Point(-1, 0);
    pub const DOWN: Self = Point(1, 0);
    pub const LEFT: Self = Point(0, -1);
    pub const RIGHT: Self = Point(0, 1);
    pub fn rotate_right(&self) -> Self {
        Point(self.1, -self.0)
    }
    pub fn rotate_left(&self) -> Self {
        Point(-self.1, self.0)
    }
    pub fn hflip(&self) -> Self {
        Point(-self.0, self.1)
    }
    pub fn vflip(&self) -> Self {
        Point(self.0, -self.1)
    }
}