pub mod part1;
pub mod part2;
use grid::Grid;

fn make_grid(input: &str) -> Grid<char> {
    input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>()
        .into()
}

fn adj4_possibilities(chr: char) -> [[char; 3]; 4] {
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

// possibilities
// # | - F 7 L J

const OBSTRUCTION_TOP: [char; 3] = ['-', 'L', 'J'];
const OBSTRUCTION_BOTTOM: [char; 3] = ['-', 'F', '7'];
const OBSTRUCTION_LEFT: [char; 3] = ['|', '7', 'J'];
const OBSTRUCTION_RIGHT: [char; 3] = ['|', 'F', 'L'];
const OBSTRUCTION: [[char; 3]; 4] = [
    OBSTRUCTION_TOP,
    OBSTRUCTION_BOTTOM,
    OBSTRUCTION_LEFT,
    OBSTRUCTION_RIGHT,
];

const VERT_TOP: [char; 3] = ['|', 'F', '7'];
const VERT_BOTTOM: [char; 3] = ['|', 'L', 'J'];
const VERT_LEFT: [char; 3] = ['|', '7', 'J'];
const VERT_RIGHT: [char; 3] = ['|', 'F', 'L'];
const VERT: [[char; 3]; 4] = [VERT_TOP, VERT_BOTTOM, VERT_LEFT, VERT_RIGHT];

const HORZ_TOP: [char; 3] = ['-', 'L', 'J'];
const HORZ_BOTTOM: [char; 3] = ['-', 'F', '7'];
const HORZ_LEFT: [char; 3] = ['-', 'F', 'L'];
const HORZ_RIGHT: [char; 3] = ['-', '7', 'J'];
const HORZ: [[char; 3]; 4] = [HORZ_TOP, HORZ_BOTTOM, HORZ_LEFT, HORZ_RIGHT];

const F_TOP: [char; 3] = ['-', 'L', 'J'];
const F_BOTTOM: [char; 3] = ['|', 'J', 'L'];
const F_LEFT: [char; 3] = ['|', '7', 'J'];
const F_RIGHT: [char; 3] = ['-', '7', 'J'];
const F: [[char; 3]; 4] = [F_TOP, F_BOTTOM, F_LEFT, F_RIGHT];

const SV_TOP: [char; 3] = ['-', 'L', 'J'];
const SV_BOTTOM: [char; 3] = ['|', 'J', 'L'];
const SV_LEFT: [char; 3] = ['-', 'F', 'L'];
const SV_RIGHT: [char; 3] = ['|', 'L', 'F'];
const SV: [[char; 3]; 4] = [SV_TOP, SV_BOTTOM, SV_LEFT, SV_RIGHT];

const L_TOP: [char; 3] = ['|', 'F', '7'];
const L_BOTTOM: [char; 3] = ['-', '7', 'F'];
const L_LEFT: [char; 3] = ['|', '7', 'J'];
const L_RIGHT: [char; 3] = ['-', '7', 'J'];
const L: [[char; 3]; 4] = [L_TOP, L_BOTTOM, L_LEFT, L_RIGHT];

const J_TOP: [char; 3] = ['|', '7', 'F'];
const J_BOTTOM: [char; 3] = ['-', '7', 'F'];
const J_LEFT: [char; 3] = ['-', 'F', 'L'];
const J_RIGHT: [char; 3] = ['|', 'L', 'F'];
const J: [[char; 3]; 4] = [J_TOP, J_BOTTOM, J_LEFT, J_RIGHT];

const TOP_EDGE_EXCLUDE: [char; 3] = ['|', 'L', 'J'];
const BOTTOM_EDGE_EXCLUDE: [char; 3] = ['|', '7', 'F'];
const LEFT_EDGE_EXCLUDE: [char; 3] = ['-', '7', 'J'];
const RIGHT_EDGE_EXCLUDE: [char; 3] = ['-', 'L', 'F'];
