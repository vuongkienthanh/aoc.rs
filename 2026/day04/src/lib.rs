pub mod part1;
pub mod part2;

fn merge(mut carrier: Vec<u8>, chunk: &[u8]) -> Option<Vec<u8>> {
    for i in 0..chunk.len() {
        match (carrier[i], chunk[i]) {
            (b'?', y) => carrier[i] = y,
            (_, b'?') => continue,
            (x, y) if x == y => continue,
            _ => return None,
        }
    }
    return Some(carrier);
}

fn find_min_instruction(line: &str) -> usize {
    let mut min = 1;
    'min: loop {
        let mut chunks_iter = line.as_bytes().chunks(min);
        let mut carrier = chunks_iter.next().unwrap().to_vec();
        for chunk in chunks_iter {
            if let Some(next_carrier) = merge(carrier, chunk) {
                carrier = next_carrier;
            } else {
                min += 1;
                continue 'min;
            }
        }
        break 'min min;
    }
}
