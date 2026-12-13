use crate::parsing::parse_input;
use crate::get_char;
use std::collections::HashMap;

pub fn process(_input: &str) -> String {
    let (input, mut ps, pl) = parse_input(_input);
    ps += 100000000000000;
    let mut hm: HashMap<usize, char> =
        input
            .char_indices()
            .fold(HashMap::new(), |mut acc, (i, c)| {
                acc.insert(i + 1, c);
                acc
            });
    let l = hm.len();

    let mut ans = String::new();
    for at in ps..ps + pl {
        ans.push(get_char(at, l, &mut hm));
    }
    ans
}


#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    pub fn fixture() -> &'static str {
r#"Seed: abcde
Password start: 60
Password length: 8"#
    }

    #[rstest]
    fn test_process_(fixture: &str) {
        assert_eq!(process(fixture), "edebcaac");
    }
}
