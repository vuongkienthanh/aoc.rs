use crate::parsing::parse_input;
use crate::transform_input;
use std::collections::BTreeSet;

/// the idea is the distance from center to corners is the same for all 4 corners
pub fn process(_input: &str) -> usize {
    let mut input = transform_input(parse_input(_input));
    // corners
    let mut consider: Vec<usize> = input
        .iter()
        .filter_map(|(k, v)| (v.len() == 2).then_some(*k))
        .collect();

    let mut seen: BTreeSet<usize> = BTreeSet::from_iter(consider.iter().copied());

    loop {
        let mut next_consider: Vec<usize> = vec![];
        for value in consider {
            for next_value in input.remove(&value).unwrap() {
                if seen.insert(next_value) {
                    next_consider.push(next_value);
                }
            }
        }
        consider = next_consider;

        if consider.len() == 1 {
            break consider[0];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case(
        "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        6
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
