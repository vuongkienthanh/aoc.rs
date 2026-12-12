pub mod parsing;
pub mod part1;
pub mod part2;

use grid::Grid;
use std::collections::BTreeMap;
use std::iter::repeat;

fn transform_input(input: Vec<(usize, Vec<usize>)>) -> BTreeMap<usize, Vec<usize>> {
    input.into_iter().fold(BTreeMap::new(), |mut m, (a, v)| {
        for b in v {
            m.entry(a).or_default().push(b);
            m.entry(b).or_default().push(a);
        }
        m
    })
}

/// the idea is stabilize the upper left corner with 4 value
/// then fill the rest
fn make_grid(mut input: BTreeMap<usize, Vec<usize>>) -> Grid<usize> {
    let side_length = input.len().isqrt();
    let mut grid = Grid::from(vec![vec![0; side_length]; side_length]);
    {
        grid[(0, 0)] = input
            .iter()
            .find_map(|(k, v)| (v.len() == 2).then_some(*k))
            .unwrap();
        let mut first_corner_connections = input.remove(&grid[(0, 0)]).unwrap();
        grid[(0, 1)] = first_corner_connections.pop().unwrap();
        grid[(1, 0)] = first_corner_connections.pop().unwrap();
        grid[(1, 1)] = input
            .get(&grid[(0, 1)])
            .unwrap()
            .iter()
            .find(|x| **x != grid[(0, 0)] && input.get(&grid[(1, 0)]).unwrap().contains(x))
            .copied()
            .unwrap();
        // clean up
        for p in [(0, 1), (1, 0), (1, 1)] {
            input.get_mut(&grid[p]).unwrap().retain(|x| {
                [(0, 0), (0, 1), (1, 0), (1, 1)]
                    .into_iter()
                    .all(|y| *x != grid[y])
            });
        }
    }

    for step in 2..side_length {
        // sides
        for i in 0..step - 1 {
            grid[(i, step)] = input.remove(&grid[(i, step - 1)]).unwrap().pop().unwrap();
            grid[(step, i)] = input.remove(&grid[(step - 1, i)]).unwrap().pop().unwrap();
        }
        // lower right four
        for x in input.remove(&grid[(step - 1, step - 1)]).unwrap() {
            if input.get(&grid[(step - 2, step)]).unwrap().contains(&x) {
                grid[(step - 1, step)] = x;
                continue;
            }
            if input.get(&grid[(step, step - 2)]).unwrap().contains(&x) {
                grid[(step, step - 1)] = x;
            }
        }
        grid[(step, step)] = input
            .get(&grid[(step - 1, step)])
            .unwrap()
            .iter()
            .find(|x| {
                **x != grid[(step - 1, step - 1)]
                    && input.get(&grid[(step, step - 1)]).unwrap().contains(x)
            })
            .copied()
            .unwrap();
        // clean up
        // up, left
        for (a, b) in (1..step + 1)
            .into_iter()
            .zip(repeat(step))
            .chain(repeat(step).zip(0..step))
        {
            input
                .get_mut(&grid[(a, b)])
                .unwrap()
                .retain(|x| *x != grid[(a - 1, b)]);
            input
                .get_mut(&grid[(b, a)])
                .unwrap()
                .retain(|x| *x != grid[(b, a - 1)]);
        }
        // down, right
        for a in 0..step {
            input
                .get_mut(&grid[(a, step)])
                .unwrap()
                .retain(|x| *x != grid[(a + 1, step)]);
            input
                .get_mut(&grid[(step, a)])
                .unwrap()
                .retain(|x| *x != grid[(step, a + 1)])
        }
    }

    // debug_assert_eq!(grid[(20, 20)], 987);
    grid
}
