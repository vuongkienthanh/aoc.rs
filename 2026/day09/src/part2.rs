use crate::{
    check_string_is_a_loop, expand_by_coords, extract_memory, make_grid, make_memory, make_strings,
    score,
};
use aoc_helper::coord::UPoint;

pub fn process(_input: &str) -> usize {
    let mut g = make_grid(_input);
    let mut memory = make_memory(&g);

    let coords: Vec<UPoint> = g
        .indexed_iter()
        .filter_map(|(i, chr)| (*chr != '.').then_some(i))
        .collect();
    expand_by_coords(&mut g, &mut memory, coords);

    while g.iter().any(|x| *x == '.') {
        let strings = make_strings(&g);
        check_string_is_a_loop(&strings, &mut memory);
        let coords = extract_memory(&mut g, &mut memory);
        expand_by_coords(&mut g, &mut memory, coords);
    }

    // for row in g.iter_rows() {
    //     for c in row {
    //         print!("{c}");
    //     }
    //     println!();
    // }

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
        662985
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
        2663193
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
