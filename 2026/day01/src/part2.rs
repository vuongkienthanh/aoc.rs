use crate::parsing::parse_input;
use fxhash::FxHashMap;

pub fn process(_input: &str) -> usize {
    let input = parse_input(_input);
    let mut hm: FxHashMap<usize, usize> = FxHashMap::default();
    for i in input {
        *hm.entry(i).or_default() += 1;
    }
    let mut ans: Vec<(usize, usize)> = hm.into_iter().collect();
    ans.sort_unstable_by(|(_, a), (_, b)| a.cmp(b));
    ans.into_iter().map(|(a, _)| a).take(3).product()
}
