pub mod part1;
pub mod part2;
pub mod parsing;
use std::collections::HashMap;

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