use crate::parsing::parse_input;
use crate::{make_grid, transform_input};

pub fn process(
    _input: &str,
    id1: (isize, isize),
    id2: (isize, isize),
    id3: (isize, isize),
    target: usize,
) -> (isize, isize) {
    let grid = make_grid(transform_input(parse_input(_input)));

    let mut actual_id1 = grid
        .indexed_iter()
        .find_map(|((a, b), val)| (*val == 1).then_some((a as isize, b as isize)))
        .unwrap();
    let mut actual_id2 = grid
        .indexed_iter()
        .find_map(|((a, b), val)| (*val == 2).then_some((a as isize, b as isize)))
        .unwrap();
    let mut actual_id3 = grid
        .indexed_iter()
        .find_map(|((a, b), val)| (*val == 3).then_some((a as isize, b as isize)))
        .unwrap();
    let mut actual_target = grid
        .indexed_iter()
        .find_map(|((a, b), val)| (*val == target).then_some((a as isize, b as isize)))
        .unwrap();

    for _ in 0..2 {
        for _ in 0..4 {
            let diff = (id1.0 - actual_id1.0, id1.1 - actual_id1.1);
            if (actual_id2.0 + diff.0, actual_id2.1 + diff.1) == id2
                && (actual_id3.0 + diff.0, actual_id3.1 + diff.1) == id3
            {
                return (actual_target.0 + diff.0, actual_target.1 + diff.1);
            }
            actual_id1 = rotate(actual_id1);
            actual_id2 = rotate(actual_id2);
            actual_id3 = rotate(actual_id3);
            actual_target = rotate(actual_target);
        }
        actual_id1 = flip(actual_id1);
        actual_id2 = flip(actual_id2);
        actual_id3 = flip(actual_id3);
        actual_target = flip(actual_target);
    }

    panic!("should have an answer")
}

fn rotate((a, b): (isize, isize)) -> (isize, isize) {
    (b, -a)
}
fn flip((a, b): (isize, isize)) -> (isize, isize) {
    (-a, b)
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
