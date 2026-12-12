use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{self, line_ending},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::separated_pair,
};

type Line = (usize, Vec<usize>);

fn parse_line(input: &str) -> IResult<&str, Line> {
    separated_pair(
        complete::usize,
        tag("-"),
        separated_list1(tag(","), complete::usize),
    )
    .parse(input)
}

pub fn parse_input(input: &str) -> Vec<Line> {
    all_consuming(separated_list1(line_ending, parse_line))
        .parse(input)
        .unwrap()
        .1
}
