use aoc_helper::coord::Point;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, alpha1, line_ending},
    combinator::all_consuming,
    multi::separated_list1,
};

#[derive(Debug)]
pub enum Line<'a> {
    At {
        name: &'a str,
        point: Point,
    },
    From {
        name: &'a str,
        from: &'a str,
        point: Point,
    },
    Btw {
        name: &'a str,
        a: &'a str,
        b: &'a str,
    },
}

fn parse_line(input: &str) -> IResult<&str, Line<'_>> {
    alt((
        (
            alpha1,
            tag(" is at "),
            complete::isize,
            tag(","),
            complete::isize,
        )
            .map(|(name, _, p0, _, p1)| Line::At {
                name,
                point: Point::from((p0, p1)),
            }),
        (
            alpha1,
            tag(" is "),
            complete::isize,
            tag(","),
            complete::isize,
            tag(" from "),
            alpha1,
        )
            .map(|(name, _, p0, _, p1, _, from)| Line::From {
                name,
                from,
                point: Point::from((p0, p1)),
            }),
        (alpha1, tag(" is between "), alpha1, tag(" and "), alpha1)
            .map(|(name, _, a, _, b)| Line::Btw { name, a, b }),
    ))
    .parse(input)
}

pub fn parse_input(input: &str) -> Vec<Line<'_>> {
    all_consuming(separated_list1(line_ending, parse_line))
        .parse(input)
        .unwrap()
        .1
}
