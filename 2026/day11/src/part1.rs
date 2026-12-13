use crate::parsing::{Action, parse_input};

pub fn process(_input: &str) -> isize {
    let input = parse_input(_input);
    let mut acc = 2026;
    for line in input {
        match line.condition {
            Some(condition) => {
                if (condition)(acc) {
                    match line.action {
                        Action::Add(x) => acc += x,
                        Action::Sub(x) => acc = x - acc,
                    }
                }
            }
            None => match line.action {
                Action::Add(x) => acc += x,
                Action::Sub(x) => acc = x - acc,
            },
        }
    }
    acc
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
        assert_eq!(process(fixture), 3545);
    }>
}