pub mod parsing;
pub mod part1;
pub mod part2;

use parsing::Line;
use num::rational::Ratio;

type Fraction2D = (Ratio<isize>, Ratio<isize>);

#[derive(Debug)]
pub struct Equation2D<'a> {
    pub lhs: Vec<(Fraction2D, &'a str)>,
    pub rhs: Fraction2D,
}

impl<'a> std::ops::Mul<Fraction2D> for Equation2D<'a> {
    type Output = Self;
    fn mul(self, rhs: Fraction2D) -> Self {
        Equation2D {
            lhs: self
                .lhs
                .into_iter()
                .map(|((coeff0, coeff1), name)| ((coeff0 * rhs.0, coeff1 * rhs.1), name))
                .collect(),
            rhs: (self.rhs.0 * rhs.0, self.rhs.1 * rhs.1),
        }
    }
}
impl<'a> std::ops::Div<Fraction2D> for Equation2D<'a> {
    type Output = Self;
    fn div(self, rhs: Fraction2D) -> Self {
        Equation2D {
            lhs: self
                .lhs
                .into_iter()
                .map(|((coeff0, coeff1), name)| ((coeff0 / rhs.0, coeff1 / rhs.1), name))
                .collect(),
            rhs: (self.rhs.0 / rhs.0, self.rhs.1 / rhs.1),
        }
    }
}

impl<'a> From<(&'a str, Line<'a>)> for Equation2D<'a> {
    fn from((name, line): (&'a str, Line<'a>)) -> Equation2D<'a> {
        match line {
            Line::At { point: Point(a, b) } => Equation2D {
                lhs: vec![((Ratio::from(1), Ratio::from(1)), name)],
                rhs: (Ratio::from(a), Ratio::from(b)),
            },
            Line::From {
                from,
                diff: Point(a, b),
            } => Equation2D {
                lhs: vec![
                    ((Ratio::from(1), Ratio::from(1)), name),
                    ((Ratio::from(-1), Ratio::from(-1)), from),
                ],
                rhs: (Ratio::from(a), Ratio::from(b)),
            },
            Line::Btw { a, b } => Equation2D {
                lhs: vec![
                    ((Ratio::from(2), Ratio::from(2)), name),
                    ((Ratio::from(-1), Ratio::from(-1)), a),
                    ((Ratio::from(-1), Ratio::from(-1)), b),
                ],
                rhs: (Ratio::from(0), Ratio::from(0)),
            },
        }
    }
}
