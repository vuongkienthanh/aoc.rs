use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{self, alpha1, line_ending},
    combinator::all_consuming,
    sequence::preceded,
};

fn parse_seed(input: &str) -> IResult<&str, &str> {
    preceded(tag("Seed: "), alpha1).parse(input)
}

fn parse_password_start(input: &str) -> IResult<&str, usize> {
    preceded(tag("Password start: "), complete::usize).parse(input)
}

fn parse_password_length(input: &str) -> IResult<&str, usize> {
    preceded(tag("Password length: "), complete::usize).parse(input)
}

pub fn parse_input(input: &str) -> (&str, usize, usize) {
    all_consuming(
        (
            parse_seed,
            line_ending,
            parse_password_start,
            line_ending,
            parse_password_length,
        )
            .map(|(seed, _, start, _, length)| (seed, start, length)),
    )
    .parse(input)
    .unwrap()
    .1
}