use crate::parsing::parse_input;
use std::collections::HashMap;

pub fn process(_input: &str) -> String {
    let (input, ps, pl) = parse_input(_input);
    let mut hm: HashMap<usize, char> =
        input
            .char_indices()
            .fold(HashMap::new(), |mut acc, (i, c)| {
                acc.insert(i + 1, c);
                acc
            });
    let l = hm.len();

    let mut ans = String::new();
    for at in ps..ps+pl {
        ans.push(get_char(at, l, &mut hm));
    }
    ans
}

fn get_char(at: usize, l: usize, hm: &mut HashMap<usize, char>) -> char {
    if let Some(ans) = hm.get(&at) {
        *ans
    } else {
        let i = find_src_index(at, l);
        if let Some(ans) = hm.get(&i).copied() {
            hm.insert(at, ans);
            ans
        } else {
            get_char(i, l, hm)
        }
    }
}

fn find_step(at: usize, l: usize) -> usize {
    let delta = 1.0 + 8.0 * (at as f64 - l as f64);
    (-1.0 + delta.sqrt()).algebraic_div(2.0).ceil() as usize
}

fn find_src_index(at: usize, l: usize) -> usize {
    let step = find_step(at, l);
    let dst_end = l + step * (step + 1) / 2;
    let i = dst_end - at;
    i + step
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    pub fn fixture() -> &'static str {
r#"Seed: abcde
Password start: 60
Password length: 8"#
    }

    #[rstest]
    fn test_process_(fixture: &str) {
        assert_eq!(process(fixture), "dceacbed");
    }
}
