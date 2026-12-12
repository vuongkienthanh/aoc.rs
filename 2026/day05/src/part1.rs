use crate::parsing::parse_input;
use std::collections::BTreeSet;

pub fn process(_input: &str) -> usize {
    let buttons = parse_input(_input);
    let mut seen = BTreeSet::from([0]);
    let mut consider = vec![0];
    for _ in 0..3 {
        let mut next_consider = vec![];
        for value in consider {
            for button in &buttons {
                let next_value = button.apply(value);
                if seen.insert(next_value) {
                    next_consider.push(next_value);
                }
            }
        }
        consider = next_consider;
    }

    seen.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
