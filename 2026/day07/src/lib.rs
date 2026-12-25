pub mod parsing;
pub mod part1;
pub mod part2;

use parsing::Line;
use num::rational::Ratio;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Fraction2D(Ratio<isize>, Ratio<isize>);

impl std::ops::Add for Fraction2D {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0, self.1 + other.1)
    }
}
impl std::ops::Mul for Fraction2D {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self(self.0 * other.0, self.1 * other.1)
    }
}
impl std::ops::Div for Fraction2D {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        Self(self.0 / other.0, self.1 / other.1)
    }
}

#[derive(Debug)]
pub struct Equation2D<'a> {
    pub lhs: Vec<(Fraction2D, &'a str)>,
    pub rhs: Fraction2D,
}

impl<'a> std::ops::Mul<Fraction2D> for Equation2D<'a> {
    type Output = Self;
    fn mul(self, fr: Fraction2D) -> Self {
        Equation2D {
            lhs: self
                .lhs
                .into_iter()
                .map(|(coeff, name)| (coeff * fr, name))
                .collect(),
            rhs: self.rhs * fr,
        }
    }
}
impl<'a> std::ops::Div<Fraction2D> for Equation2D<'a> {
    type Output = Self;
    fn div(self, fr: Fraction2D) -> Self {
        Equation2D {
            lhs: self
                .lhs
                .into_iter()
                .map(|(coeff, name)| (coeff / fr, name))
                .collect(),
            rhs: self.rhs / fr,
        }
    }
}
impl<'a> std::ops::Add for Equation2D<'a> {
    type Output = Self;
    fn add(mut self, other: Self) -> Self {
        self.rhs = self.rhs + other.rhs;

        for (coeff2, name2) in other.lhs {
            for (coeff1, name1) in &mut self.lhs {
                if *name1 == name2 {
                    *coeff1 = *coeff1 + coeff2;
                }
            }
        }
        self.lhs
            .retain(|(coeff, _)| *coeff != Fraction2D(Ratio::from(0), Ratio::from(0)));
        self
    }
}

impl<'a> From<(&'a str, Line<'a>)> for Equation2D<'a> {
    fn from((name, line): (&'a str, Line<'a>)) -> Equation2D<'a> {
        match line {
            Line::At { point: Point(a, b) } => Equation2D {
                lhs: vec![(Fraction2D(Ratio::from(1), Ratio::from(1)), name)],
                rhs: Fraction2D(Ratio::from(a), Ratio::from(b)),
            },
            Line::From {
                from,
                diff: Point(a, b),
            } => Equation2D {
                lhs: vec![
                    (Fraction2D(Ratio::from(1), Ratio::from(1)), name),
                    (Fraction2D(Ratio::from(-1), Ratio::from(-1)), from),
                ],
                rhs: Fraction2D(Ratio::from(a), Ratio::from(b)),
            },
            Line::Btw { a, b } => Equation2D {
                lhs: vec![
                    (Fraction2D(Ratio::from(2), Ratio::from(2)), name),
                    (Fraction2D(Ratio::from(-1), Ratio::from(-1)), a),
                    (Fraction2D(Ratio::from(-1), Ratio::from(-1)), b),
                ],
                rhs: Fraction2D(Ratio::from(0), Ratio::from(0)),
            },
        }
    }
}
