use nom::{
    IResult, Parser, branch::alt, bytes::complete::tag, character::complete,
    combinator::all_consuming, multi::separated_list1, sequence::delimited,
};

#[derive(Debug)]
pub enum Item {
    Push(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

fn parse_item(input: &str) -> IResult<&str, Item> {
    alt((
        delimited(tag("["), complete::usize, tag("]")).map(|x| Item::Push(x)),
        delimited(tag("[*"), complete::usize, tag("]")).map(|x| Item::Mul(x)),
        delimited(tag("[/"), complete::usize, tag("]")).map(|x| Item::Div(x)),
        (
            tag("["),
            complete::usize,
            tag("->"),
            complete::usize,
            tag("]"),
        )
            .map(|(_, a, _, b, _)| Item::Replace(a, b)),
        tag("[oct]").map(|_| Item::Oct),
        tag("[bksp]").map(|_| Item::Bksp),
    ))
    .parse(input)
}

pub fn parse_input(input: &str) -> Vec<Item> {
    all_consuming(separated_list1(tag(" "), parse_item))
        .parse(input)
        .unwrap()
        .1
}
