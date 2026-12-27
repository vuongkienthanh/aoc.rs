pub mod parsing;
pub mod part1;
pub mod part2;

use parsing::Line;
use num::{Signed, rational::Ratio};
use num::{Signed, rational::Ratio};

pub type Coeff = Ratio<isize>;

#[derive(Debug)]
pub struct Equation<'a> {
    pub lhs: Vec<(Coeff, &'a str)>,
    pub rhs: Coeff,
}

impl<'a> std::ops::Neg for Equation<'a> {
    type Output = Self;
    fn neg(mut self) -> Self {
        self.lhs.iter_mut().for_each(|(coeff, _)| *coeff = -*coeff);
        self.rhs = -self.rhs;
        self
    }
}

impl<'a> std::ops::Mul<Coeff> for Equation<'a> {
    type Output = Self;
    fn mul(self, fr: Coeff) -> Self {
        Equation {
            lhs: self
                .lhs
                .into_iter()
                .map(|(coeff, name)| (coeff * fr, name))
                .collect(),
            rhs: self.rhs * fr,
        }
    }
}
impl<'a> std::ops::Div<Coeff> for Equation<'a> {
    type Output = Self;
    fn div(self, fr: Coeff) -> Self {
        Equation {
            lhs: self
                .lhs
                .into_iter()
                .map(|(coeff, name)| (coeff / fr, name))
                .collect(),
            rhs: self.rhs / fr,
        }
    }
}
impl<'a> std::ops::Add for Equation<'a> {
    type Output = Self;
    fn add(mut self, other: Self) -> Self {
        self.rhs = self.rhs + other.rhs;

        'outer: for (coeff2, name2) in other.lhs {
            for (coeff1, name1) in &mut self.lhs {
                if *name1 == name2 {
                    *coeff1 = *coeff1 + coeff2;
                    continue 'outer;
                }
            }
            self.lhs.push((coeff2, name2));
        }
        self.lhs.retain(|(coeff, _)| *coeff != Coeff::from(0));
        self
    }
}

pub fn solve_X<'a>(
    mut system: BTreeMap<usize, Equation<'a>>,
    mut map: BTreeMap<&'a str, Vec<usize>>,
    mut X_equation: Equation<'a>,
) -> isize {
    while let Some((coeff, name)) = X_equation.lhs.pop() {
        print!("X + ");
        for (coeff, name) in X_equation.lhs.iter() {
            print!("{}/{} {name} + ", coeff.numer(), coeff.denom());
        }
        println!("< {}/{} {name} > = {}/{}", coeff.numer(), coeff.denom(), X_equation.rhs.numer(), X_equation.rhs.denom());
        let mut combined_equation = Equation {
            lhs: vec![],
            rhs: Ratio::from(0),
        };
        for idx in map.remove(name).unwrap() {
            if let Some(mut equation) = system.remove(&idx) {
                if equation
                    .lhs
                    .iter()
                    .find_map(|(coeff2, name2)| (*name2 == name).then_some(coeff2))
                    .unwrap()
                    .is_negative()
                {
                    equation = -equation;
                    // println!("extract {equation:?}");
                }
                combined_equation = combined_equation + equation;
            }
        }
        // println!("current: {X_equation:?}");
        // println!("pop: {coeff:?} {name}");
        // println!("{combined_equation:?}");

        let coeff2 = combined_equation
            .lhs
            .extract_if(.., |(_, name2)| *name2 == name)
            .next()
            .unwrap()
            .0;
        combined_equation = -combined_equation / coeff2 * coeff;
        X_equation = X_equation + combined_equation;
    }
    assert_eq!(X_equation.rhs.denom(), &1);
    *X_equation.rhs.numer()
}

pub fn x_equation_system_and_map_and_target<'a>(
    input: &[(&'a str, Line<'a>)],
) -> (
    BTreeMap<usize, Equation<'a>>,
    BTreeMap<&'a str, Vec<usize>>,
    Equation<'a>,
) {
    let mut system = BTreeMap::new();
    let mut map: BTreeMap<&'a str, Vec<usize>> = BTreeMap::new();
    let mut target: Option<Equation<'a>> = None;
    for (i, item) in input.iter().enumerate() {
        let mut equation = x_equation_from(item);
        if equation.lhs.iter().find(|(_, name)| name == &"X").is_some() {
            equation.lhs.retain(|(_, name)| name != &"X");
            target = Some(equation);
        } else {
            for (_, name) in equation.lhs.iter() {
                map.entry(*name).or_default().push(i);
            }
            system.insert(i, equation);
        }
    }
    (system, map, target.unwrap())
}

fn x_equation_from<'a>((name, line): &(&'a str, Line<'a>)) -> Equation<'a> {
    match line {
        Line::At { point } => Equation {
            lhs: vec![(Coeff::from(1), name)],
            rhs: Coeff::from(point.0),
        },
        Line::From { from, diff } => Equation {
            lhs: vec![(Coeff::from(1), name), (Coeff::from(-1), from)],
            rhs: Coeff::from(diff.0),
        },
        Line::Btw { a, b } => Equation {
            lhs: vec![
                (Coeff::from(2), name),
                (Coeff::from(-1), a),
                (Coeff::from(-1), b),
            ],
            rhs: Coeff::from(0),
        },
    }
}
