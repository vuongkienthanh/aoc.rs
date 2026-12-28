pub mod parsing;
pub mod part1;
pub mod part2;

use num::rational::Ratio;

pub type F = Ratio<isize>;

#[derive(Debug)]
pub struct Equation<'a> {
    pub lhs: Vec<(F, &'a str)>,
    pub x: F,
    pub y: F,
}

impl<'a> std::ops::Neg for Equation<'a> {
    type Output = Self;
    fn neg(mut self) -> Self {
        self.lhs.iter_mut().for_each(|(coeff, _)| *coeff = -*coeff);
        self.x = -self.x;
        self.y = -self.y;
        self
    }
}

impl<'a> std::ops::Mul<F> for Equation<'a> {
    type Output = Self;
    fn mul(self, f: F) -> Self {
        Equation {
            lhs: self
                .lhs
                .into_iter()
                .map(|(coeff, name)| (coeff * f, name))
                .collect(),
            x: self.x * f,
            y: self.y * f,
        }
    }
}
impl<'a> std::ops::Div<F> for Equation<'a> {
    type Output = Self;
    fn div(self, f: F) -> Self {
        Equation {
            lhs: self
                .lhs
                .into_iter()
                .map(|(coeff, name)| (coeff / f, name))
                .collect(),
            x: self.x / f,
            y: self.y / f,
        }
    }
}
impl<'a> std::ops::Add for Equation<'a> {
    type Output = Self;
    fn add(mut self, other: Self) -> Self {
        self.x = self.x + other.x;
        self.y = self.y + other.y;

        'outer: for (coeff2, name2) in other.lhs {
            for (coeff1, name1) in &mut self.lhs {
                if *name1 == name2 {
                    *coeff1 = *coeff1 + coeff2;
                    continue 'outer;
                }
            }
            self.lhs.push((coeff2, name2));
        }
        self.lhs.retain(|(coeff, _)| *coeff != F::from(0));
        self
    }
}
