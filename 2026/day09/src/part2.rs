use crate::{expand_by_coords, extract_memory, get_out_dir, make_grid, make_memory, score};
use aoc_helper::coord::{Direction, Point, UPoint};
use grid::Grid;
use std::collections::BTreeMap;

const OFFSET: [Point; 4] = Point::ADJ4;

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
        update_memory_by_strings(&mut memory, strings);
        let coords = extract_memory(&mut g, &mut memory);
        expand_by_coords(&mut g, &mut memory, coords);
    }

    score(g)
}

/// vec of (head, tail)
fn make_strings(g: &Grid<char>) -> Vec<((UPoint, usize), (UPoint, usize))> {
    fn walk(
        g: &Grid<char>,
        seen: &mut Grid<bool>,
        (mut idx, mut dir): (UPoint, usize),
    ) -> (UPoint, usize) {
        loop {
            let new_idx = idx + OFFSET[dir];
            match g[new_idx] {
                '#' => panic!(),
                '.' => break,
                chr => {
                    dir = get_out_dir(chr, dir);
                    idx = new_idx;
                    seen[idx] = true;
                }
            }
        }
        (idx, dir)
    }
    let mut list = vec![];
    let mut seen = Grid::init(g.rows(), g.cols(), false);

    for (idx, c) in g.indexed_iter() {
        let (bw_dir, fw_dir) = match c {
            'F' if !seen[idx] => (Direction::DOWN, Direction::RIGHT),
            'L' if !seen[idx] => (Direction::UP, Direction::RIGHT),
            '7' if !seen[idx] => (Direction::DOWN, Direction::LEFT),
            'J' if !seen[idx] => (Direction::UP, Direction::LEFT),
            '-' if !seen[idx] => (Direction::LEFT, Direction::RIGHT),
            '|' if !seen[idx] => (Direction::UP, Direction::DOWN),
            _ => continue,
        };
        let (fw_idx, fw_dir) = walk(g, &mut seen, (idx, fw_dir));
        let (bw_idx, bw_dir) = walk(g, &mut seen, (idx, bw_dir));
        list.push(((bw_idx, bw_dir), (fw_idx, fw_dir)));
    }
    list
}

fn update_memory_by_strings(
    memory: &mut BTreeMap<UPoint, Vec<char>>,
    strings: Vec<((UPoint, usize), (UPoint, usize))>,
) {
    for ((head_idx, head_dir), (tail_idx, tail_dir)) in strings {
        let next_head = head_idx + OFFSET[head_dir];
        let next_tail = tail_idx + OFFSET[tail_dir];
        // top
        if (next_tail.0 + 1, next_tail.1) == next_head {
            let h = match head_dir {
                x if x == Direction::RIGHT => 'J',
                x if x == Direction::UP => '|',
                x if x == Direction::LEFT => 'L',
                _ => panic!(),
            };
            let t = match tail_dir {
                x if x == Direction::RIGHT => '7',
                x if x == Direction::DOWN => '|',
                x if x == Direction::LEFT => 'F',
                _ => panic!(),
            };
            memory.get_mut(&(next_head)).unwrap().retain(|x| *x != h);
            memory.get_mut(&(next_tail)).unwrap().retain(|x| *x != t);
        }
        // right
        if (next_head.0, next_head.1 + 1) == next_tail {
            let h = match head_dir {
                x if x == Direction::DOWN => 'L',
                x if x == Direction::RIGHT => '-',
                x if x == Direction::UP => 'F',
                _ => panic!(),
            };
            let t = match tail_dir {
                x if x == Direction::DOWN => 'J',
                x if x == Direction::LEFT => '-',
                x if x == Direction::UP => '7',
                _ => panic!(),
            };
            memory.get_mut(&(next_head)).unwrap().retain(|x| *x != h);
            memory.get_mut(&(next_tail)).unwrap().retain(|x| *x != t);
        }
        // bottom
        if (next_head.0 + 1, next_head.1) == next_tail {
            let h = match head_dir {
                x if x == Direction::RIGHT => '7',
                x if x == Direction::DOWN => '|',
                x if x == Direction::LEFT => 'F',
                _ => panic!(),
            };
            let t = match tail_dir {
                x if x == Direction::RIGHT => 'J',
                x if x == Direction::UP => '|',
                x if x == Direction::LEFT => 'L',
                _ => panic!(),
            };
            memory.get_mut(&(next_head)).unwrap().retain(|x| *x != h);
            memory.get_mut(&(next_tail)).unwrap().retain(|x| *x != t);
        }
        // left
        if (next_tail.0, next_tail.1 + 1) == next_head {
            let h = match head_dir {
                x if x == Direction::DOWN => 'J',
                x if x == Direction::LEFT => '-',
                x if x == Direction::UP => '7',
                _ => panic!(),
            };
            let t = match tail_dir {
                x if x == Direction::DOWN => 'L',
                x if x == Direction::RIGHT => '-',
                x if x == Direction::UP => 'F',
                _ => panic!(),
            };
            memory.get_mut(&(next_head)).unwrap().retain(|x| *x != h);
            memory.get_mut(&(next_tail)).unwrap().retain(|x| *x != t);
        }
    }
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
