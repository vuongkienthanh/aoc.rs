use crate::char_to_position;
use crate::parsing::parse_input;

pub fn process(_input: &str) -> usize {
    let mut counts: [usize; 6] = [0; 6];
    for p in parse_input(_input) {
        counts[char_to_position(p)] += 1;
    }
    let mut pos = 0;
    let mut distance = counts[0] * 6;
    for next_pos in (1..6).rev() {
        if counts[next_pos] > 0 {
            distance += (6 + next_pos - pos) % 6;
            distance += (counts[next_pos] - 1) * 6;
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
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
