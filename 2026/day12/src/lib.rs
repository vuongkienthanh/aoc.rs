pub mod part1;
pub mod parsing;


pub fn process<const E: usize>(_input: &str) -> usize {
    let map = Map::<E>::new(parse_input(_input));
todo!()
    }

pub struct Map<const E: usize> {
    map: HashMap<char, Vec<Vec<char>>>,
    paths: HashMap<char, [usize; 6]>,
    pub len: usize,
    memory: [HashMap<char, [(Vec<usize>, Vec<usize>, usize);6]>;E],
}

impl<const E:usize> Map<E> {
    pub fn new(input: Vec<(char, Vec<Vec<char>>, Vec<Vec<char>>)>) -> Self {
        let mut map = HashMap::new();
        let mut paths = HashMap::new();
        for (name, recursive, mundane) in input {
            map.insert(name, recursive);
            paths.insert(name, mundane_step_count(mundane));
        }
        let len = map.get(&'T').unwrap().len();
        let memory = std::array::from_fn(|_| HashMap::new());
        Self { map, paths, len , memory}
    }
    // pub fn get(&mut self, i: char, expansion: usize) -> Option<[usize, 6]> {
        
    // }
}


pub const TOP: usize = 0b1;
pub const RIGHT: usize = 0b10;
pub const BOTTOM: usize = 0b100;
pub const LEFT: usize = 0b1000;
pub const LOC: [usize; 4] = [TOP, RIGHT, BOTTOM, LEFT];
pub const PATHS: [usize; 6] = [0b11, 0b101, 0b1001, 0b110, 0b1010, 0b1100];

pub const fn path_idx(path: usize) -> usize {
    match path {
        0b11 => 0,   // TOP_RIGHT
        0b101 => 1,  // TOP_BOTTOM
        0b1001 => 2, // TOP_LEFT
        0b110 => 3,  // RIGHT_BOTTOM
        0b1010 => 4, // RIGHT_LEFT
        0b1100 => 5, // BOTTOM_LEFT
        _ => panic!(),
    }
}

fn mundane_step_count(mundane: Vec<Vec<char>>) -> [usize; 6] {
    let len = mundane.len();
    let (mid, max) = (len / 2, len - 1);
    let (top, right, bottom, left) = ((0, mid), (mid, max), (max, mid), (mid, 0));
    let mut ans = [usize::MAX; 6];
    for (i, start, end) in [
        (0, top, right),
        (1, top, bottom),
        (2, top, left),
        (3, right, bottom),
        (4, right, left),
        (5, bottom, left),
    ] {
        if mundane[start.0][start.1] == '#' || mundane[end.0][end.1] == '#' {
            continue;
        }
        let mut step = 0;
        let mut seen = mundane.clone();
        let mut current = vec![start];
        'outer: while !current.is_empty() {
            let mut new = vec![];
            for p in current {
                if p == end {
                    ans[i] = step;
                    break 'outer;
                }
                seen[p.0][p.1] = '#';
                for adj in Point::ADJ4
                    .into_iter()
                    .filter_map(|offset| checked_add_point(p, offset, len, len))
                {
                    if seen[adj.0][adj.1] == '.' {
                        seen[adj.0][adj.1] = '#';
                        new.push(adj);
                    }
                }
            }
            current = new;
            step += 1;
        }
    }
    ans
}
