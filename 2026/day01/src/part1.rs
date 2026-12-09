use crate::parsing::parse_input;
use fxhash::FxHashMap;

pub fn process(_input: &str) -> usize {
    let input = parse_input(_input);
    let mut hm: FxHashMap<usize, usize> = FxHashMap::default();
    for i in input {
        *hm.entry(i).or_default() += 1;
    }
    let mut ans: Vec<(usize, usize)> = hm.into_iter().collect();
    ans.sort_unstable_by(|(_, a), (_, b)| a.cmp(b));
    ans.into_iter().map(|(a, _)| a).rev().take(3).product()
}
#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case(
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        186276
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
