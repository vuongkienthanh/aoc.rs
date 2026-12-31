use nom::{
    IResult, Parser,
    bytes::complete::{tag, take_while1},
    character::complete::{alphanumeric1, anychar, line_ending},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::delimited,
};

type Item = (char, Vec<Vec<char>>, Vec<Vec<char>>);

fn parse_name(input: &str) -> IResult<&str, char> {
    delimited(tag("Room \""), anychar, tag("\":")).parse(input)
}

fn parse_recurse(input: &str) -> IResult<&str, Vec<Vec<char>>> {
    separated_list1(
        line_ending,
        alphanumeric1.map(|v: &str| v.chars().collect()),
    )
    .parse(input)
}
pub fn parse_mundane(input: &str) -> IResult<&str, Vec<Vec<char>>> {
    separated_list1(
        line_ending,
        take_while1(|x: char| x == '.' || x == '#').map(|v: &str| v.chars().collect()),
    )
    .parse(input)
}

fn parse_item(input: &str) -> IResult<&str, Item> {
    (
        parse_name,
        (line_ending, line_ending),
        parse_recurse,
        (line_ending, line_ending),
        parse_mundane,
    )
        .map(|(a, _, b, _, c)| (a, b, c))
        .parse(input)
}

pub fn parse_input(input: &str) -> Vec<Item> {
    all_consuming(separated_list1(
        (line_ending, line_ending, line_ending),
        parse_item,
    ))
    .parse(input)
    .unwrap()
    .1
}
