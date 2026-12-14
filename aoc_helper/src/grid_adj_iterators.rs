type U = (usize, usize);
type U2 = [U; 2];
type U3 = [U; 3];
type U4 = [U; 4];

pub fn corners(rows: usize, cols: usize) -> [(U, U2); 4] {
    [
        ((0, 0), [(0, 1), (1, 0)]),
        ((rows - 1, 0), [(rows - 1, 1), (rows - 2, 0)]),
        ((0, cols - 1), [(0, cols - 2), (1, cols - 1)]),
        (
            (rows - 1, cols - 1),
            [(rows - 2, cols - 1), (rows - 1, cols - 2)],
        ),
    ]
}
pub fn top_edge(_rows: usize, cols: usize) -> Vec<(U, U3)> {
    (1..cols - 1)
        .map(|c| ((0, c), [(0, c - 1), (0, c + 1), (1, c)]))
        .collect()
}
pub fn bottom_edge(rows: usize, cols: usize) -> Vec<(U, U3)> {
    (1..cols - 1)
        .map(|c| {
            (
                (rows - 1, c),
                [(rows - 1, c - 1), (rows - 1, c + 1), (rows - 2, c)],
            )
        })
        .collect()
}
pub fn left_edge(rows: usize, _cols: usize) -> Vec<(U, U3)> {
    (1..rows - 1)
        .map(|r| ((r, 0), [(r - 1, 0), (r + 1, 0), (r, 1)]))
        .collect()
}
pub fn right_edge(rows: usize, cols: usize) -> Vec<(U, U3)> {
    (1..rows - 1)
        .map(|r| {
            (
                (r, cols - 1),
                [(r - 1, cols - 1), (r + 1, cols - 1), (r, cols - 2)],
            )
        })
        .collect()
}
pub fn adj_inner(rows: usize, cols: usize) -> Vec<(U, U4)> {
    let mut ans = vec![];
    for r in 1..rows - 1 {
        for c in 1..cols - 1 {
            ans.push(((r, c), [(r - 1, c), (r, c - 1), (r, c + 1), (r + 1, c)]));
        }
    }
    ans
}
