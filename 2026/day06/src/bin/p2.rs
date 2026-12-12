use day06::part2::process;
fn main() {
    let input = include_str!("../input.txt")
        .trim_end_matches("\r\n")
        .trim_end_matches("\n");
    let (a, b) = process(input, (47, 30), (29, 59), (56, 35), 2026);
    println!("{a},{b}");
}
