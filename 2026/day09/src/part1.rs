use crate::{expand_by_coords, make_grid, make_memory, score};
use aoc_helper::coord::UPoint;

pub fn process(_input: &str) -> usize {
    let mut g = make_grid(_input);
    let mut memory = make_memory(&g);

    let coords: Vec<UPoint> = g
        .indexed_iter()
        .filter_map(|(i, chr)| (*chr != '.').then_some(i))
        .collect();

    expand_by_coords(&mut g, &mut memory, coords);

    score(g)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case(
        "...#..
......
F...F.
L..7..
......
...#..",
        290521
    )]
    #[case(
        "F-7
|#|
L-J",
        50104
    )]
    #[case(
        "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        1853455
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
