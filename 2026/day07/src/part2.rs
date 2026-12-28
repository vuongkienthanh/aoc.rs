use crate::equation::{Equation, F};
use crate::parsing::{Line, parse_input};
use std::collections::BTreeMap;
use num::Signed;

pub fn process(_input: &str) -> (isize, isize) {
    let input = parse_input(_input);
    let (system, map, target) = equation_system_and_map_and_targets(input);
    solve(system, map, target)
}

pub fn solve<'a>(
    mut system: BTreeMap<usize, Equation<'a>>,
    mut map: BTreeMap<&'a str, Vec<usize>>,
    mut X_equation: Equation<'a>,
) -> (isize,isize) {
    while let Some((coeff, name)) = X_equation.lhs.pop() {
        print!("X + ");
        for (coeff, name) in X_equation.lhs.iter() {
            print!("{}/{} {name} + ", coeff.numer(), coeff.denom());
        }
        println!(
            "< {}/{} {name} > = {}/{}, {}/{}",
            coeff.numer(),
            coeff.denom(),
            X_equation.x.numer(),
            X_equation.x.denom(),
            X_equation.y.numer(),
            X_equation.y.denom(),
        );
        let mut combined_equation = Equation {
            lhs: vec![],
            x: F::from(0),
            y: F::from(0),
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
                }
                combined_equation = combined_equation + equation;
            }
        }

        let coeff2 = combined_equation
            .lhs
            .extract_if(.., |(_, name2)| *name2 == name)
            .next()
            .unwrap()
            .0;
        combined_equation = -combined_equation / coeff2 * coeff;
        X_equation = X_equation + combined_equation;
    }
    assert_eq!(X_equation.x.denom(), &1);
    assert_eq!(X_equation.y.denom(), &1);
    (*X_equation.x.numer(), *X_equation.y.numer())
}

pub fn equation_system_and_map_and_targets<'a>(
    input: Vec<(&'a str, Line<'a>)>,
) -> (
    BTreeMap<usize, Equation<'a>>,
    BTreeMap<&'a str, Vec<usize>>,
    Equation<'a>
) {
    let mut system = BTreeMap::new();
    let mut map: BTreeMap<&'a str, Vec<usize>> = BTreeMap::new();
    for (i, item) in input.into_iter().enumerate() {
        let equation = equation_from(item);
        for (_, name) in equation.lhs.iter() {
            map.entry(*name).or_default().push(i);
        }
        system.insert(i, equation);
    }
    // trim
    loop {
        let mut is_changed = false;
        for (_, v) in map.extract_if(.., |k, v| v.len() == 1 && k != &"X") {
            system.remove(v.first().unwrap());
            is_changed = true;
        }

        if !is_changed {
            break;
        } else {
            map.values_mut()
                .for_each(|v| v.retain(|i| system.contains_key(i)));
        }
    }

    let mut target = system
        .remove(map.remove(&"X").unwrap().first().unwrap())
        .unwrap();
    target.lhs.retain(|(_, name)| name != &"X");
    (system, map, target)
}

fn equation_from<'a>((name, line): (&'a str, Line<'a>)) -> Equation<'a> {
    match line {
        Line::At { point } => Equation {
            lhs: vec![(F::from(1), name)],
            x: F::from(point.0),
            y: F::from(point.1),
        },
        Line::From { from, diff } => Equation {
            lhs: vec![(F::from(1), name), (F::from(-1), from)],
            x: F::from(diff.0),
            y: F::from(diff.1),
        },
        Line::Btw { a, b } => Equation {
            lhs: vec![(F::from(2), name), (F::from(-1), a), (F::from(-1), b)],
            x: F::from(0),
            y: F::from(0),
        },
    }
}
