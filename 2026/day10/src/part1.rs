use aoc_helper::coord::Point;
use grid::Grid;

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
        .map(|mut region| {
            let robots: Vec<Vec<(usize, usize)>> = region
                .indexed_iter()
                .filter_map(|(idx, c)| (c == &b'@').then_some(vec![idx]))
                .collect();
            let mut sum = 0;
            'outer: for mut robot in robots {
                let mut step = 0;
                loop {
                    step += 1;
                    let mut new_robot = vec![];
                    for r in robot {
                        region[r] = b'#';
                        for adj in Point::ADJ4.map(|offset| r + offset) {
                            match region[adj] {
                                b'#' => continue,
                                b'S' => {
                                    sum += step;
                                    continue 'outer;
                                }
                                b'.' => new_robot.push(adj),
                                _ => panic!(),
                            }
                        }
                    }
                    robot = new_robot;
                }
            }
            sum
        })
        .product()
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
        assert_eq!(process(fixture), 48384);
    }
}
