pub mod part1;
pub mod part2;
pub mod part2b;
use aoc_helper::coord::{Direction, Point, UPoint, checked_add_point};
use grid::Grid;
use std::collections::BTreeMap;

const OFFSET: [Point; 4] = Point::ADJ4;

fn make_grid(input: &str) -> Grid<char> {
    let mut g: Grid<char> = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>()
        .into();
    // set up corners
    let rows = g.rows();
    let cols = g.cols();
    if g[(0, 0)] == '.' {
        g[(0, 0)] = 'F';
    }
    if g[(0, cols - 1)] == '.' {
        g[(0, cols - 1)] = '7';
    }
    if g[(rows - 1, 0)] == '.' {
        g[(rows - 1, 0)] = 'L';
    }
    if g[(rows - 1, cols - 1)] == '.' {
        g[(rows - 1, cols - 1)] = 'J';
    }
    g
}
fn make_memory(g: &Grid<char>) -> BTreeMap<UPoint, Vec<char>> {
    let rows = g.rows();
    let cols = g.cols();
    let mut memory: BTreeMap<UPoint, Vec<char>> = BTreeMap::new();
    for (idx, _) in g.iter_row(0).enumerate().filter(|(_, c)| **c == '.') {
        memory
            .entry((0, idx))
            .and_modify(|set| set.retain(|x| TOP_EDGE.contains(x)))
            .or_insert(TOP_EDGE.to_vec());
    }
    for (idx, _) in g.iter_row(rows - 1).enumerate().filter(|(_, c)| **c == '.') {
        memory
            .entry((rows - 1, idx))
            .and_modify(|set| set.retain(|x| BOTTOM_EDGE.contains(x)))
            .or_insert(BOTTOM_EDGE.to_vec());
    }
    for (idx, _) in g.iter_col(0).enumerate().filter(|(_, c)| **c == '.') {
        memory
            .entry((idx, 0))
            .and_modify(|set| set.retain(|x| LEFT_EDGE.contains(x)))
            .or_insert(LEFT_EDGE.to_vec());
    }
    for (idx, _) in g.iter_col(cols - 1).enumerate().filter(|(_, c)| **c == '.') {
        memory
            .entry((idx, cols - 1))
            .and_modify(|set| set.retain(|x| RIGHT_EDGE.contains(x)))
            .or_insert(RIGHT_EDGE.to_vec());
    }
    memory
}

fn adj4(chr: char) -> [[char; 3]; 4] {
    match chr {
        '#' => OBSTRUCTION,
        '|' => VERT,
        '-' => HORZ,
        'F' => F,
        'L' => L,
        '7' => SV,
        'J' => J,
        _ => unreachable!(),
    }
}

const OBSTRUCTION_TOP: [char; 3] = ['-', 'L', 'J'];
const OBSTRUCTION_RIGHT: [char; 3] = ['|', 'F', 'L'];
const OBSTRUCTION_BOTTOM: [char; 3] = ['-', 'F', '7'];
const OBSTRUCTION_LEFT: [char; 3] = ['|', '7', 'J'];
const OBSTRUCTION: [[char; 3]; 4] = [
    OBSTRUCTION_TOP,
    OBSTRUCTION_RIGHT,
    OBSTRUCTION_BOTTOM,
    OBSTRUCTION_LEFT,
];

const VERT_TOP: [char; 3] = ['|', 'F', '7'];
const VERT_RIGHT: [char; 3] = ['|', 'F', 'L'];
const VERT_BOTTOM: [char; 3] = ['|', 'L', 'J'];
const VERT_LEFT: [char; 3] = ['|', '7', 'J'];
const VERT: [[char; 3]; 4] = [VERT_TOP, VERT_RIGHT, VERT_BOTTOM, VERT_LEFT];

const HORZ_TOP: [char; 3] = ['-', 'L', 'J'];
const HORZ_RIGHT: [char; 3] = ['-', '7', 'J'];
const HORZ_BOTTOM: [char; 3] = ['-', 'F', '7'];
const HORZ_LEFT: [char; 3] = ['-', 'F', 'L'];
const HORZ: [[char; 3]; 4] = [HORZ_TOP, HORZ_RIGHT, HORZ_BOTTOM, HORZ_LEFT];

const F_TOP: [char; 3] = ['-', 'L', 'J'];
const F_RIGHT: [char; 3] = ['-', '7', 'J'];
const F_BOTTOM: [char; 3] = ['|', 'J', 'L'];
const F_LEFT: [char; 3] = ['|', '7', 'J'];
const F: [[char; 3]; 4] = [F_TOP, F_RIGHT, F_BOTTOM, F_LEFT];

const SV_TOP: [char; 3] = ['-', 'L', 'J'];
const SV_RIGHT: [char; 3] = ['|', 'L', 'F'];
const SV_BOTTOM: [char; 3] = ['|', 'J', 'L'];
const SV_LEFT: [char; 3] = ['-', 'F', 'L'];
const SV: [[char; 3]; 4] = [SV_TOP, SV_RIGHT, SV_BOTTOM, SV_LEFT];

const L_TOP: [char; 3] = ['|', 'F', '7'];
const L_RIGHT: [char; 3] = ['-', '7', 'J'];
const L_BOTTOM: [char; 3] = ['-', '7', 'F'];
const L_LEFT: [char; 3] = ['|', '7', 'J'];
const L: [[char; 3]; 4] = [L_TOP, L_RIGHT, L_BOTTOM, L_LEFT];

const J_TOP: [char; 3] = ['|', '7', 'F'];
const J_RIGHT: [char; 3] = ['|', 'L', 'F'];
const J_BOTTOM: [char; 3] = ['-', '7', 'F'];
const J_LEFT: [char; 3] = ['-', 'F', 'L'];
const J: [[char; 3]; 4] = [J_TOP, J_RIGHT, J_BOTTOM, J_LEFT];

const TOP_EDGE: [char; 3] = ['-', '7', 'F'];
const RIGHT_EDGE: [char; 3] = ['|', '7', 'J'];
const BOTTOM_EDGE: [char; 3] = ['-', 'L', 'J'];
const LEFT_EDGE: [char; 3] = ['|', 'L', 'F'];

fn update_memory_by_coords(
    g: &Grid<char>,
    memory: &mut BTreeMap<UPoint, Vec<char>>,
    coords: Vec<UPoint>,
) {
    let rows = g.rows();
    let cols = g.cols();
    for i in coords {
        for (adj, pv) in OFFSET
            .into_iter()
            .map(|dir| checked_add_point(i, dir, rows, cols))
            .zip(adj4(g[i]))
            .filter_map(|(opt_adj, pv)| opt_adj.map(|adj| (adj, pv)))
            .filter(|(adj, _)| g[*adj] == '.')
        {
            memory
                .entry(adj)
                .and_modify(|set| set.retain(|x| pv.contains(x)))
                .or_insert(pv.to_vec());
        }
    }
}

/// return new confirmed coords
fn extract_memory(g: &mut Grid<char>, memory: &mut BTreeMap<UPoint, Vec<char>>) -> Vec<UPoint> {
    let mut updated = vec![];
    for (i, mut set) in memory.extract_if(.., |_, v| v.len() == 1) {
        let chr = set.pop().unwrap();
        g[i] = chr;
        updated.push(i);
    }
    updated
}

fn expand_by_coords(
    g: &mut Grid<char>,
    memory: &mut BTreeMap<UPoint, Vec<char>>,
    mut consider: Vec<UPoint>,
) {
    while !consider.is_empty() {
        update_memory_by_coords(g, memory, consider);
        consider = extract_memory(g, memory);
    }
}

// out_dir is the direction leads out of char
fn get_out_dir(chr: char, in_dir: usize) -> usize {
    match (chr, in_dir) {
        ('-', d) if d == Direction::LEFT => d,
        ('-', d) if d == Direction::RIGHT => d,
        ('|', d) if d == Direction::UP => d,
        ('|', d) if d == Direction::DOWN => d,
        ('F', d) if d == Direction::LEFT => Direction::DOWN,
        ('F', d) if d == Direction::UP => Direction::RIGHT,
        ('L', d) if d == Direction::LEFT => Direction::UP,
        ('L', d) if d == Direction::DOWN => Direction::RIGHT,
        ('7', d) if d == Direction::RIGHT => Direction::DOWN,
        ('7', d) if d == Direction::UP => Direction::LEFT,
        ('J', d) if d == Direction::RIGHT => Direction::UP,
        ('J', d) if d == Direction::DOWN => Direction::LEFT,
        _ => panic!("{chr} {in_dir}"),
    }
}

fn score(g: Grid<char>) -> usize {
    g.indexed_into_iter()
        .map(|((r, c), chr)| match chr {
            '|' => 2 * (1 + r + 1000 * c),
            '-' => 3 * (1 + r + 1000 * c),
            'F' => 5 * (1 + r + 1000 * c),
            '7' => 7 * (1 + r + 1000 * c),
            'L' => 11 * (1 + r + 1000 * c),
            'J' => 13 * (1 + r + 1000 * c),
            _ => 0,
        })
        .sum()
}
