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
        for c2 in trees
            .iter()
            .rev()
            .take_while(|(r, _)| r == &r1)
            .map(|(_, c)| *c)
        {
            let side_length = c1 - c2;
            if let Some(r2) = r1.checked_sub(side_length)
                && trees.contains(&(r2, c1))
                && trees.contains(&(r2, c2))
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
        ".#..#
.....
.....
.#..#
.....",
        1
    )]
    #[case(
        ".....
.....
.##..
.##..
.....",
        1
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        1
    )]
    #[case(
        "#..#
.##.
.##.
#..#",
        2
    )]
    #[case(
        "#...#
.....
..#.#
.....
#.#.#",
        2
    )]
    #[case(
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        2
    )]
    #[case(
        ".##..
.##.#
.....
#.##.
..##.",
        2
    )]
    #[case(
        "#.#.#
.....
#.#.#
.....
#.#.#",
        5
    )]
    #[case(
        "#####
#####
#####
#####
#####",
        30
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(process(input), expected);
    }
}
