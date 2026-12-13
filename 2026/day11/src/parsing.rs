use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, line_ending},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::{preceded, terminated},
};

pub enum Action {
    Add(isize),
    Sub(isize),
}
type Condition = Box<dyn Fn(isize) -> bool>;

pub struct Line {
    pub action: Action,
    pub condition: Option<Condition>,
}

fn parse_line(input: &str) -> IResult<&str, Line> {
    (
        preceded(
            tag("acc = "),
            alt((
                preceded(tag("acc + "), complete::isize).map(|x| Action::Add(x)),
                terminated(complete::isize, tag(" - acc")).map(|x| Action::Sub(x)),
            )),
        ),
        alt((
            preceded(tag(" if acc > "), complete::isize)
                .map(|x| Some(Box::new(move |acc| acc > x) as Condition)),
            preceded(tag(" if acc < "), complete::isize)
                .map(|x| Some(Box::new(move |acc| acc < x) as Condition)),
            tag("").map(|_| None),
        )),
    )
        .map(|(action, condition)| Line { action, condition })
        .parse(input)
}

pub fn parse_input(input: &str) -> Vec<Line> {
    all_consuming(separated_list1(line_ending, parse_line))
        .parse(input)
        .unwrap()
        .1
}
