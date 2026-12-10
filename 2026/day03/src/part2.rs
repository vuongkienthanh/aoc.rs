use std::collections::BTreeSet;

pub fn process(_input: &str) -> usize {
    let mut trees = BTreeSet::new();
    for (r, line) in _input.lines().enumerate() {
        for (c, i) in line.char_indices() {
            if i == '#' {
                trees.insert((r, c));
            }
        }
    }
    let mut ans = 0;

    while let Some((r1, c1)) = trees.pop_last() {
        for (r2, c2) in trees.iter().filter(|(_, c)| c < &c1) {
            let (cdiff, rdiff) = (c1 - c2, r1 - r2);
            if let Some(r3) = r2.checked_sub(cdiff)
                && trees.contains(&(r3, c2 + rdiff))
                && trees.contains(&(r1 - cdiff, c1 + rdiff))
            {
                ans += 1;
            }
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        ".#...
....#
.....
#....
...#.",
        1
    )]
    #[case(
        "..#..
.....
#...#
.....
..#..",
        1
    )]
    #[case(
        "....#..
.......
#......
.......
......#
.......
..#....",
        1
    )]
    #[case(
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        6
    )]
    #[case(
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        6
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        5
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######",
        196
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
