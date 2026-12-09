use nom::{IResult, Parser, character::complete, combinator::all_consuming, multi::many0};

type Item = char;

fn parse_item(input: &str) -> IResult<&str, Item> {
    complete::anychar(input)
}

pub fn parse_input(input: &str) -> Vec<Item> {
    all_consuming(many0(parse_item)).parse(input).unwrap().1
}
