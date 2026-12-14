use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, line_ending},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::{preceded, terminated},
};

#[derive(Debug, Clone, Copy)]
pub enum Action {
    Add(isize),
    Sub(isize),
}

#[derive(Debug, Clone, Copy)]
pub enum Condition {
    Gt(isize),
    Lt(isize),
}

#[derive(Debug)]
pub struct Line {
    pub condition: Option<Condition>,
    pub action_true: Action,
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
            preceded(tag(" if acc > "), complete::isize).map(|x| Some(Condition::Gt(x))),
            preceded(tag(" if acc < "), complete::isize).map(|x| Some(Condition::Lt(x))),
            tag("").map(|_| None),
        )),
    )
        .map(|(action_true, condition)| Line {
            condition,
            action_true,
        })
        .parse(input)
}

pub fn parse_input(input: &str) -> Vec<Line> {
    all_consuming(separated_list1(line_ending, parse_line))
        .parse(input)
        .unwrap()
        .1
}
