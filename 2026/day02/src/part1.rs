use crate::char_to_position;
use crate::parsing::parse_input;

pub fn process(_input: &str) -> usize {
    let input: Vec<usize> = parse_input(_input)
        .into_iter()
        .map(char_to_position)
        .collect();
    let mut pos = 0;
    let mut distance = 0;
    for next_pos in input {
        if next_pos == pos {
            distance += 6;
        } else {
            distance += (6 + next_pos - pos) % 6;
            pos = next_pos;
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
