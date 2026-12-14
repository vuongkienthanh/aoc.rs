use crate::{
    BOTTOM_EDGE_EXCLUDE, LEFT_EDGE_EXCLUDE, RIGHT_EDGE_EXCLUDE, TOP_EDGE_EXCLUDE,
    adj4_possibilities, make_grid,
};
use aoc_helper::coord::{Point, checked_add_point};
use grid::Grid;
use std::collections::BTreeMap;

fn setup_corners(g: &mut Grid<char>) {
    let rows = g.rows();
    let cols = g.cols();
    if g[(0, 0)] == '.' {
        g[(0, 0)] = 'F';
    }
    if g[(0, cols - 1)] == '.' {
        g[(0, cols - 1)] = '7';
    }
    if g[(rows - 1, 0)] == '.' {
        g[(rows - 1, 0)] = 'L';
    }
    if g[(rows - 1, cols - 1)] == '.' {
        g[(rows - 1, cols - 1)] = 'J';
    }
}

fn clean_up_edges(
    newly_added_points: Vec<(usize, usize)>,
    memory: &mut BTreeMap<(usize, usize), Vec<char>>,
    rows: usize,
    cols: usize,
) {
    for (a, b) in newly_added_points {
        if a == 0 {
            memory
                .get_mut(&(a, b))
                .unwrap()
                .retain(|chr| !TOP_EDGE_EXCLUDE.contains(chr));
        }
        if a == rows - 1 {
            memory
                .get_mut(&(a, b))
                .unwrap()
                .retain(|chr| !BOTTOM_EDGE_EXCLUDE.contains(chr));
        }
        if b == 0 {
            memory
                .get_mut(&(a, b))
                .unwrap()
                .retain(|chr| !LEFT_EDGE_EXCLUDE.contains(chr));
        }
        if b == cols - 1 {
            memory
                .get_mut(&(a, b))
                .unwrap()
                .retain(|chr| !RIGHT_EDGE_EXCLUDE.contains(chr));
        }
    }
}
pub fn process(_input: &str) -> usize {
    let mut g = make_grid(_input);
    let rows = g.rows();
    let cols = g.cols();
    setup_corners(&mut g);

    let mut consider: Vec<(usize, usize)> = g
        .indexed_iter()
        .filter_map(|(i, chr)| (*chr != '.').then_some(i))
        .collect();
    let mut memory: BTreeMap<(usize, usize), Vec<char>> = BTreeMap::new();

    while !consider.is_empty() {
        let mut new_consider = vec![];
        let mut newly_added_points: Vec<(usize, usize)> = vec![];

        for i in consider {
            for (adj, p) in Point::ADJ4
                .into_iter()
                .map(|dir| checked_add_point(i, dir, rows, cols))
                .zip(adj4_possibilities(g[i]))
                .filter_map(|(opt_adj, p)| opt_adj.map(|adj| (adj, p)))
                .filter(|(adj, _)| g[*adj] == '.')
            {
                memory
                    .entry(adj)
                    .and_modify(|set| {
                        set.retain(|chr| p.contains(chr));
                    })
                    .or_insert_with(|| {
                        newly_added_points.push(adj);
                        p.into()
                    });
            }
        }

        clean_up_edges(newly_added_points, &mut memory, rows, cols);
        for (i, mut set) in memory.extract_if(.., |_, v| v.len() == 1) {
            let chr = set.pop().unwrap();
            g[i] = chr;
            new_consider.push(i);
        }

        consider = new_consider;
    }

    g.indexed_into_iter()
        .map(|((r, c), chr)| match chr {
            '|' => 2 * (1 + r + 1000 * c),
            '-' => 3 * (1 + r + 1000 * c),
            'F' => 5 * (1 + r + 1000 * c),
            '7' => 7 * (1 + r + 1000 * c),
            'L' => 11 * (1 + r + 1000 * c),
            'J' => 13 * (1 + r + 1000 * c),
            _ => 0,
        })
        .sum()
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
