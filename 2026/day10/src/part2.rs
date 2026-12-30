use aoc_helper::coord::Point;
use grid::Grid;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn process(_input: &str) -> usize {
    _input
        .split("\n\n")
        .map(|region| {
            Grid::from(
                region
                    .lines()
                    .map(|line| line.as_bytes().to_vec())
                    .collect::<Vec<_>>(),
            )
        })
        .map(|region| {
            let starts: Vec<(usize, usize)> = region
                .iter_row(1)
                .enumerate()
                .filter_map(|(c, x)| (x == &b'@').then_some((1, c)))
                .collect();
            let dist = build_dist_map(region);
            let mut heap = BinaryHeap::new();
            heap.push((0, Reverse(0), starts.clone()));
            let mut seen: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();
            seen.insert(starts.clone(), 0);
            loop {
                let (_, Reverse(step), robots) = heap.pop().unwrap();
                if robots.iter().all(|idx| dist[*idx] == 0) {
                    break step;
                }
                for offset in Point::ADJ4 {
                    let new_robots: Vec<(usize, usize)> = robots
                        .iter()
                        .map(|old| {
                            let new = *old + offset;
                            if dist[new] < usize::MAX { new } else { *old }
                        })
                        .collect();
                    if let Some(old_step) = seen.get(&new_robots) {
                        if step + 1 >= *old_step {
                            continue;
                        }
                    }
                    let h = heuristic(&new_robots, &dist);
                    seen.insert(new_robots.clone(), step + 1);
                    heap.push((Reverse(step + h), Reverse(step + 1), new_robots));
                }
            }
        })
        .product()
}

fn heuristic(robots: &[(usize, usize)], map: &Grid<usize>) -> usize {
    robots.into_iter().map(|idx| map[&idx]).max().unwrap()
}

fn build_dist_map(region: Grid<u8>) -> Grid<usize> {
    let mut current: Vec<(usize, usize)> = region
        .iter_row(region.rows() - 2)
        .enumerate()
        .filter_map(|(c, x)| (x == &b'S').then_some((region.rows() - 2, c)))
        .collect();
    let mut map: Grid<usize> = region.map(|x| match x {
        b'#' => usize::MAX,
        _ => usize::MAX - 1,
    });

    for end in &current {
        map[*end] = 0;
    }
    let mut dist = 0;
    while !current.is_empty() {
        let mut new = vec![];
        dist += 1;
        for p in current {
            for adj in Point::ADJ4.map(|offset| p + offset) {
                if map[adj] == usize::MAX - 1 {
                    map[adj] = dist;
                    new.push(adj);
                }
            }
        }
        current = new;
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    pub fn fixture() -> &'static str {
        r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#
    }
    #[rstest]
    fn test_process_(fixture: &str) {
        assert_eq!(process(fixture), 21 * 16 * 34);
    }
}
