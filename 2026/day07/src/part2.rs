use crate::parsing::{Line, parse_input};
use aoc_helper::coord::Point;
use fxhash::FxHashMap;

pub fn process(_input: &str) -> (isize, isize) {
    let mut input = parse_input(_input);
    let mut known: FxHashMap<&str, Point> = FxHashMap::default();
    let mut prev_len = 0;
    let original_len = input.len();

    loop {
        let mut new_input = vec![];

        for (name, line) in input {
            match line {
                Line::At { point } => {
                    known.insert(name, point);
                }
                Line::From { from, diff } => match (known.get(name), known.get(from)) {
                    (None, Some(p)) => {
                        known.insert(name, *p + diff);
                    }
                    (Some(p), None) => {
                        known.insert(from, *p - diff);
                    }
                    _ => new_input.push((name, line)),
                },
                Line::Btw { a, b } => match (known.get(name), known.get(a), known.get(b)) {
                    (None, Some(x), Some(y)) => {
                        known.insert(name, (*x + *y) / 2);
                    }
                    (Some(x), Some(y), None) => {
                        known.insert(b, *x * 2 - *y);
                    }
                    (Some(x), None, Some(y)) => {
                        known.insert(a, *x * 2 - *y);
                    }
                    _ => new_input.push((name, line)),
                },
            }
        }

        input = new_input;
        if let Some(p) = known.remove("X") {
            return p.into();
        }
        if prev_len == known.len() {
            assert_eq!(known.len() + input.len(), original_len);

            break;
        } else {
            prev_len = known.len();
        }
    }
    panic!("no answer")
}
