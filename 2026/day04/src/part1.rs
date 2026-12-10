use crate::find_min_instruction;
use rayon::prelude::*;

pub fn process(_input: &str) -> usize {
    _input
        .par_lines()
        .map(|line| find_min_instruction(line))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case(
        "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
        16
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
