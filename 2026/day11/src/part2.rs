use crate::compress;
use crate::parsing::{Action, Condition, parse_input};
use aoc_helper::range::merge;

pub fn process(_input: &str) -> usize {
    let input = compress(parse_input(_input));
    let mut ranges = vec![(2026isize, 2026isize)];
    for instruction in input.into_iter().rev() {
        let mut new_ranges = vec![];

        for range in ranges {
            let rt = transform_range(range, instruction.action_true);
            if let Some(r) = trim_true(rt, instruction.condition) {
                new_ranges.push(r);
            }
            let rf = transform_range(range, instruction.action_false);
            if let Some(r) = trim_false(rf, instruction.condition) {
                new_ranges.push(r);
            }
        }
        ranges = merge(new_ranges);
    }
    ranges.into_iter().map(|(a, b)| (b - a + 1) as usize).sum()
}

fn transform_range((start, end): (isize, isize), action: Action) -> (isize, isize) {
    match action {
        Action::Add(x) => (start - x, end - x),
        Action::Sub(x) => (x - end, x - start),
    }
}

fn trim_true((a, b): (isize, isize), condition: Condition) -> Option<(isize, isize)> {
    match condition {
        Condition::Gt(x) => (x < b).then_some((a.max(x + 1), b)),
        Condition::Lt(x) => (a < x).then_some((a, b.min(x - 1))),
    }
}
fn trim_false((a, b): (isize, isize), condition: Condition) -> Option<(isize, isize)> {
    match condition {
        Condition::Gt(x) => (a <= x).then_some((a, b.min(x))),
        Condition::Lt(x) => (x <= b).then_some((a.max(x), b)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    pub fn fixture() -> &'static str {
        r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"#
    }

    #[rstest]
    fn test_process_(fixture: &str) {
        assert_eq!(process(fixture), 40);
    }
}

