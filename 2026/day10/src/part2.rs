use aoc_helper::coord::Point;
use grid::Grid;
use std::collections::HashSet;

#[derive(Default, Clone, Copy)]
enum Cell {
    #[default]
    Wall,
    Cost(usize),
}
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
                .indexed_iter()
                .filter_map(|(idx, c)| (c == &b'@').then_some(idx))
                .collect();
            let map = build_cost_map(region);
            let mut seen: HashSet<Vec<(usize, usize)>> = HashSet::new();
            let mut current = vec![starts];
            let mut step = 0;
            'outer: loop {
                step += 1;
                let mut new = vec![];
                for robots in current {
                    for offset in Point::ADJ4 {
                        let new_robots: Vec<(usize, usize)> = robots
                            .iter()
                            .map(|r| {
                                let adj = *r + offset;
                                if matches!(map[adj], Cell::Cost(_)) {
                                    adj
                                } else {
                                    *r
                                }
                            })
                            .collect();
                        if new_robots.iter().zip(&robots).any(|(new, old)| {
                            match (map[*new], map[*old]) {
                                (Cell::Cost(new), Cell::Cost(old)) => new < old,
                                _ => panic!(),
                            }
                        }) && seen.insert(new_robots.clone())
                        {
                            if new_robots.iter().all(|r| matches!(map[*r], Cell::Cost(0))) {
                                break 'outer;
                            }
                            new.push(new_robots);
                        }
                    }
                }
                current = new;
            }
            dbg!(step)
        })
        .product()
}

fn build_cost_map(region: Grid<u8>) -> Grid<Cell> {
    let ends: Vec<(usize, usize)> = region
        .indexed_iter()
        .filter_map(|(idx, c)| (c == &b'S').then_some(idx))
        .collect();
    let mut seen: Grid<bool> = region.clone().map(|c| false);
    let mut map: Grid<Cell> = region.map(|c| match c {
        b'#' => Cell::Wall,
        _ => Cell::Cost(0),
    });
    for end in ends {
        let mut cost = 0;
        seen[end] = true;
        let mut current = vec![end];
        while !current.is_empty() {
            cost += 1;
            let mut new = vec![];
            for p in current {
                for adj in Point::ADJ4.map(|offset| p + offset) {
                    if !matches!(map[adj], Cell::Wall) && seen[adj] == false {
                        map[adj] = Cell::Cost(cost);
                        seen[adj] = true;
                        new.push(adj);
                    }
                }
            }
            current = new;
        }
    }
    for r in map.iter_rows() {
        for c in r {
            match c {
                Cell::Wall => print!("## "),
                Cell::Cost(cost) => print!("{:02} ", cost),
            }
        }
        println!();
    }
    println!();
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
