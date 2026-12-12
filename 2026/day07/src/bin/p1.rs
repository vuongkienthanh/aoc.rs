use day07::part1::process;
fn main() {
    let input = include_str!("../input.txt")
        .trim_end_matches("\r\n")
        .trim_end_matches("\n");
    let p = process(input);
    println!("{},{}", p.0, p.1);
}
