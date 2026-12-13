pub mod parsing;
pub mod part1;
pub mod part2;
use parsing::{Action, Condition, Line};

#[derive(Debug)]
struct Instruction {
    condition: Condition,
    action_true: Action,
    action_false: Action,
}

fn merge_action(a: Action, b: Action) -> Action {
    match (a, b) {
        (Action::Add(x), Action::Add(y)) => Action::Add(x + y),
        (Action::Add(x), Action::Sub(y)) => Action::Sub(y - x),
        (Action::Sub(x), Action::Add(y)) => Action::Sub(x + y),
        (Action::Sub(x), Action::Sub(y)) => Action::Add(y - x),
    }
}

fn compress(input: Vec<Line>) -> Vec<Instruction> {
    // println!("before compression len={}", input.len());
    let mut ans = vec![];
    let mut current: Action = Action::Add(0);

    for line in input {
        let new_action_true = merge_action(current.clone(), line.action_true);
        if let Some(condition) = line.condition {
            let new_condition = match (current.clone(), condition) {
                (Action::Add(x), Condition::Gt(c)) => Condition::Gt(c - x),
                (Action::Add(x), Condition::Lt(c)) => Condition::Lt(c - x),
                (Action::Sub(x), Condition::Gt(c)) => Condition::Lt(x - c),
                (Action::Sub(x), Condition::Lt(c)) => Condition::Gt(x - c),
            };
            ans.push(Instruction {
                condition: new_condition,
                action_true: new_action_true,
                action_false: current,
            });
            current = Action::Add(0);
        } else {
            current = new_action_true;
        }
    }
    let last = ans.last_mut().unwrap();
    last.action_true = merge_action(last.action_true.clone(), current.clone());
    last.action_false = merge_action(last.action_false.clone(), current);

    // println!("after compression len={}", ans.len());
    // for line in &ans {
    //     println!("{line:?}");
    // }
    ans
}
