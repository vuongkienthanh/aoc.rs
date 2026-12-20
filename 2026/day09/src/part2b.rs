use crate::{expand_by_coords, extract_memory, get_out_dir, make_grid, make_memory, score};
use aoc_helper::coord::{Direction, Point, UPoint};
use grid::Grid;
use std::collections::{BTreeMap, BTreeSet};

const OFFSET: [Point; 4] = Point::ADJ4;

pub fn process(_input: &str) -> usize {
    let mut g = make_grid(_input);
    let mut memory = make_memory(&g);

    let coords: Vec<UPoint> = g
        .indexed_iter()
        .filter_map(|(i, chr)| (*chr != '.').then_some(i))
        .collect();
    expand_by_coords(&mut g, &mut memory, coords);

    let mut heads = make_heads(&g);

    while !heads.is_empty() {
        update_memory_by_heads(&mut memory, &heads);
        let coords = extract_memory(&mut g, &mut memory);
        expand_by_coords(&mut g, &mut memory, coords);
        expand_heads(&g, &mut heads);
    }
    // for row in g.iter_rows() {
    //     for c in row {
    //         print!("{c}");
    //     }
    //     println!();
    // }

    score(g)
}

/// btmap of head_idx = (head_dir, tail_idx)
fn make_heads(g: &Grid<char>) -> BTreeMap<(UPoint, usize), (UPoint, usize)> {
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
    let mut list: BTreeMap<(UPoint, usize), (UPoint, usize)> = BTreeMap::new();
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
        list.insert((fw_idx, fw_dir), (bw_idx, bw_dir));
        list.insert((bw_idx, bw_dir), (fw_idx, fw_dir));
    }
    list
}

fn update_memory_by_heads(
    memory: &mut BTreeMap<UPoint, Vec<char>>,
    heads: &BTreeMap<(UPoint, usize), (UPoint, usize)>,
) {
    let mut seen: BTreeSet<UPoint> = BTreeSet::new();
    for ((head_idx, head_dir), (tail_idx, tail_dir)) in heads {
        if seen.contains(head_idx) {
            continue;
        }
        seen.insert(*tail_idx);

        let next_head = *head_idx + OFFSET[*head_dir];
        let next_tail = *tail_idx + OFFSET[*tail_dir];
        // top
        if (next_tail.0 + 1, next_tail.1) == next_head {
            let h = match head_dir {
                x if *x == Direction::RIGHT => 'J',
                x if *x == Direction::UP => '|',
                x if *x == Direction::LEFT => 'L',
                _ => panic!(),
            };
            let t = match tail_dir {
                x if *x == Direction::RIGHT => '7',
                x if *x == Direction::DOWN => '|',
                x if *x == Direction::LEFT => 'F',
                _ => panic!(),
            };
            memory.get_mut(&(next_head)).unwrap().retain(|x| *x != h);
            memory.get_mut(&(next_tail)).unwrap().retain(|x| *x != t);
        }
        // right
        if (next_head.0, next_head.1 + 1) == next_tail {
            let h = match head_dir {
                x if *x == Direction::DOWN => 'L',
                x if *x == Direction::RIGHT => '-',
                x if *x == Direction::UP => 'F',
                _ => panic!(),
            };
            let t = match tail_dir {
                x if *x == Direction::DOWN => 'J',
                x if *x == Direction::LEFT => '-',
                x if *x == Direction::UP => '7',
                _ => panic!(),
            };
            memory.get_mut(&(next_head)).unwrap().retain(|x| *x != h);
            memory.get_mut(&(next_tail)).unwrap().retain(|x| *x != t);
        }
        // bottom
        if (next_head.0 + 1, next_head.1) == next_tail {
            let h = match head_dir {
                x if *x == Direction::RIGHT => '7',
                x if *x == Direction::DOWN => '|',
                x if *x == Direction::LEFT => 'F',
                _ => panic!(),
            };
            let t = match tail_dir {
                x if *x == Direction::RIGHT => 'J',
                x if *x == Direction::UP => '|',
                x if *x == Direction::LEFT => 'L',
                _ => panic!(),
            };
            memory.get_mut(&(next_head)).unwrap().retain(|x| *x != h);
            memory.get_mut(&(next_tail)).unwrap().retain(|x| *x != t);
        }
        // left
        if (next_tail.0, next_tail.1 + 1) == next_head {
            let h = match head_dir {
                x if *x == Direction::DOWN => 'J',
                x if *x == Direction::LEFT => '-',
                x if *x == Direction::UP => '7',
                _ => panic!(),
            };
            let t = match tail_dir {
                x if *x == Direction::DOWN => 'L',
                x if *x == Direction::RIGHT => '-',
                x if *x == Direction::UP => 'F',
                _ => panic!(),
            };
            memory.get_mut(&(next_head)).unwrap().retain(|x| *x != h);
            memory.get_mut(&(next_tail)).unwrap().retain(|x| *x != t);
        }
    }
}

fn expand_heads(g: &Grid<char>, heads: &mut BTreeMap<(UPoint, usize), (UPoint, usize)>) {
    let all_heads: Vec<(UPoint, usize)> = heads.keys().cloned().collect();
    for (mut mid, mut mid_dir) in all_heads {
        if let Some(left) = heads.remove(&(mid, mid_dir)) {
            loop {
                let next_mid = mid + OFFSET[mid_dir];
                if let Some(right) = heads.remove(&(next_mid, Direction::reverse(mid_dir))) {
                    if let Some(dst) = heads.get_mut(&left) {
                        *dst = right;
                    }
                    if let Some(dst) = heads.get_mut(&right) {
                        *dst = left;
                    }

                    break;
                } else {
                    match g[next_mid] {
                        '.' => {
                            heads.insert((mid, mid_dir), left);
                            *heads.get_mut(&left).unwrap() = (mid, mid_dir);
                            break;
                        }
                        '#' => panic!(),
                        x => {
                            mid = next_mid;
                            mid_dir = get_out_dir(x, mid_dir);
                        }
                    }
                }
            }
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
