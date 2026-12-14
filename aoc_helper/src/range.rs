//! This module provides function to works with inclusive ranges represented as a tuple of (T, T)

use num_traits::{ConstOne, Num};

/// merge 2 ranges together, if success return the merged range, otherwise return None
pub fn merge_two_ranges<T>(a: (T, T), b: (T, T)) -> Option<(T, T)>
where
    T: Num + PartialOrd + ConstOne + Copy,
{
    if a.0 <= b.0 && a.1 >= b.1 {
        return Some((a.0, a.1));
    }
    if a.0 >= b.0 && a.1 <= b.1 {
        return Some((b.0, b.1));
    }
    if a.0 <= b.0 && a.1 + T::ONE >= b.0 && a.1 <= b.1 {
        return Some((a.0, b.1));
    }
    if a.0 >= b.0 && a.0 <= b.1 + T::ONE && a.1 >= b.1 {
        return Some((b.0, a.1));
    }
    None
}

/// merge all ranges in `input`
pub fn merge<T>(mut input: Vec<(T, T)>) -> Vec<(T, T)>
where
    T: Num + PartialOrd + ConstOne + Ord + Copy,
{
    if input.len() <= 1 {
        return input;
    }
    let mut ans = vec![];
    input.sort_unstable_by(|(a, _), (b, _)| b.cmp(a));
    let mut current = input.pop().unwrap();
    while let Some(r) = input.pop() {
        if let Some(merged) = merge_two_ranges(current, r) {
            current = merged;
        } else {
            ans.push(current);
            current = r;
        }
    }
    ans.push(current);
    ans
}
