use crate::parsing::parse_input;
use crate::{make_grid, transform_input};
use aoc_helper::coord::Point;

pub fn process(
    _input: &str,
    id1: (isize, isize),
    id2: (isize, isize),
    id3: (isize, isize),
    target: usize,
) -> (isize, isize) {
    let grid = make_grid(transform_input(parse_input(_input)));
    let id1 = Point::from(id1);
    let id2 = Point::from(id2);
    let id3 = Point::from(id3);

    let mut actual_id1 = grid
        .indexed_iter()
        .find_map(|((a, b), val)| (*val == 1).then_some(Point(a as isize, b as isize)))
        .unwrap();
    let mut actual_id2 = grid
        .indexed_iter()
        .find_map(|((a, b), val)| (*val == 2).then_some(Point(a as isize, b as isize)))
        .unwrap();
    let mut actual_id3 = grid
        .indexed_iter()
        .find_map(|((a, b), val)| (*val == 3).then_some(Point(a as isize, b as isize)))
        .unwrap();
    let mut actual_target = grid
        .indexed_iter()
        .find_map(|((a, b), val)| (*val == target).then_some(Point(a as isize, b as isize)))
        .unwrap();

    for _ in 0..2 {
        for _ in 0..4 {
            let diff = id1 - actual_id1;
            if actual_id2 + diff == id2 && actual_id3 + diff == id3 {
                return (actual_target + diff).into();
            }
            actual_id1 = actual_id1.rotate_right();
            actual_id2 = actual_id2.rotate_right();
            actual_id3 = actual_id3.rotate_right();
            actual_target = actual_target.rotate_right();
        }
        actual_id1 = actual_id1.hflip();
        actual_id2 = actual_id2.hflip();
        actual_id3 = actual_id3.hflip();
        actual_target = actual_target.hflip();
    }

    panic!("should have an answer")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        (11,20),
        (10,22),
        (12,20),
        7,
        (12,22),
    )]
    fn test_process(
        #[case] input: &str,
        #[case] id1: (isize, isize),
        #[case] id2: (isize, isize),
        #[case] id3: (isize, isize),
        #[case] target: usize,
        #[case] expected: (isize, isize),
    ) {
        assert_eq!(process(input, id1, id2, id3, target), expected);
    }
}
