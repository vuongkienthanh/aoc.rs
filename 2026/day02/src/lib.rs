pub mod parsing;
pub mod part1;
pub mod part2;

fn char_to_position(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("should be roygbv"),
    }
}
