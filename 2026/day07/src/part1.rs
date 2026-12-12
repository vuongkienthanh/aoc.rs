use crate::parsing::{Line, parse_input};
use aoc_helper::coord::Point;
use fxhash::FxHashMap;

pub fn process(_input: &str) -> (isize, isize) {
    let mut input = parse_input(_input);
    let mut known = input
        .extract_if(.., |line| match line {
            Line::At { name, point } => true,
            _ => false,
        })
        .map(|line| match line {
            Line::At { name, point } => (name, point),
            _ => unreachable!(),
        })
        .collect::<FxHashMap<&str, Point>>();

    // for (k, v) in known {
    //     println!("{k}: {v:?}");
    // }

    todo!("part1");
    // panic!("should have an answer")
}

fn locate<'a>(
    name: &'a str,
    input: &mut Vec<Line<'a>>,
    known: &mut FxHashMap<&str, Point>,
) -> Point {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    pub fn fixture() -> &'static str {
        r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#
    }
    #[rstest]
    fn test_process_(fixture: &str) {
        assert_eq!(process(fixture), (10185, 13797));
    }
}
