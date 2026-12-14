use crate::parsing::{Line, parse_input};
use aoc_helper::coord::Point;
use fxhash::FxHashMap;

pub fn process(_input: &str) -> (isize, isize) {
    let mut input: FxHashMap<&str, Line<'_>> = parse_input(_input).into_iter().collect();
    let mut known: FxHashMap<&str, Point> = FxHashMap::default();
    locate("SHOVEL", &mut input, &mut known).into()
}

fn locate<'a>(
    name: &'a str,
    input: &mut FxHashMap<&'a str, Line<'a>>,
    known: &mut FxHashMap<&'a str, Point>,
) -> Point {
    if let Some(p) = known.get(name) {
        *p
    } else {
        let p = match input.remove(name).unwrap() {
            Line::At { point } => point,
            Line::From { from, diff } => locate(from, input, known) + diff,
            Line::Btw { a, b } => (locate(a, input, known) + locate(b, input, known)) / 2,
        };
        known.insert(name, p);
        p
    }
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
