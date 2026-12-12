use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, alpha1, line_ending},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair, terminated},
};

enum Line {
    At()
}

fn parse_line(input: &str) -> IResult<&str, Line> {
    todo!()
}

pub fn parse_input(input: &str) -> Vec<Line> {
    all_consuming(separated_list1(line_ending, parse_line))
        .parse(input)
        .unwrap()
        .1
}
