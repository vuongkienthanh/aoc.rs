pub type _1d = (isize, isize);
pub type _2d = (_1d, _1d);
pub type _3d = (_1d, _1d, _1d);

pub fn try_intersect_1d((a0, a1): _1d, (b0, b1): _1d) -> Option<_1d> {
    if b1 < a0 || b0 > a1 {
        None
    } else {
        Some((a0.max(b0), a1.min(b1)))
    }
}

/// assume a and b is intersected and a contains b
pub fn cut_1d((a0, a1): _1d, (b0, b1): _1d) -> Vec<_1d> {
    [
        (a0, b0 - 1),
        // (b0, b1),
        (b1 + 1, a1),
    ]
    .into_iter()
    .filter_map(|(start, end)| (start <= end).then_some((start, end)))
    .collect()
}

pub fn try_intersect_2d((a, b): _2d, (x, y): _2d) -> Option<_2d> {
    match (try_intersect_1d(a, x), try_intersect_1d(b, y)) {
        (Some(d), Some(e)) => Some((d, e)),
        _ => None,
    }
}

/// assume a and b is intersected and a contains b
pub fn cut_2d(((a0, a1), (b0, b1)): _2d, ((x0, x1), (y0, y1)): _2d) -> Vec<_2d> {
    [
        ((a0, x0 - 1), (b0, y0 - 1)),
        ((a0, x0 - 1), (y0, y1)),
        ((a0, x0 - 1), (y1 + 1, b1)),
        ((x0, x1), (b0, y0 - 1)),
        // ((x0, x1), (y0, y1)),
        ((x0, x1), (y1 + 1, b1)),
        ((x1 + 1, a1), (b0, y0 - 1)),
        ((x1 + 1, a1), (y0, y1)),
        ((x1 + 1, a1), (y1 + 1, b1)),
    ]
    .into_iter()
    .filter_map(|((start0, end0), (start1, end1))| {
        (start0 <= end0 && start1 <= end1).then_some(((start0, end0), (start1, end1)))
    })
    .collect()
}

pub fn try_intersect_3d((a, b, c): _3d, (x, y, z): _3d) -> Option<_3d> {
    match (
        try_intersect_1d(a, x),
        try_intersect_1d(b, y),
        try_intersect_1d(c, z),
    ) {
        (Some(d), Some(e), Some(f)) => Some((d, e, f)),
        _ => None,
    }
}

/// assume a and b is intersected and a contains b
pub fn cut_3d(
    ((a0, a1), (b0, b1), (c0, c1)): _3d,
    ((x0, x1), (y0, y1), (z0, z1)): _3d,
) -> Vec<_3d> {
    [
        ////
        ((a0, x0 - 1), (b0, y0 - 1), (c0, z0 - 1)),
        ((a0, x0 - 1), (b0, y0 - 1), (z0, z1)),
        ((a0, x0 - 1), (b0, y0 - 1), (z1 + 1, c1)),
        //
        ((a0, x0 - 1), (y0, y1), (c0, z0 - 1)),
        ((a0, x0 - 1), (y0, y1), (z0, z1)),
        ((a0, x0 - 1), (y0, y1), (z1 + 1, c1)),
        //
        ((a0, x0 - 1), (y1 + 1, b1), (c0, z0 - 1)),
        ((a0, x0 - 1), (y1 + 1, b1), (z0, z1)),
        ((a0, x0 - 1), (y1 + 1, b1), (z1 + 1, c1)),
        ////
        ((x0, x1), (b0, y0 - 1), (c0, z0 - 1)),
        ((x0, x1), (b0, y0 - 1), (z0, z1)),
        ((x0, x1), (b0, y0 - 1), (z1 + 1, c1)),
        //
        ((x0, x1), (y0, y1), (c0, z0 - 1)),
        // ((x0, x1), (y0, y1), (z0, z1)),
        ((x0, x1), (y0, y1), (z1 + 1, c1)),
        //
        ((x0, x1), (y1 + 1, b1), (c0, z0 - 1)),
        ((x0, x1), (y1 + 1, b1), (z0, z1)),
        ((x0, x1), (y1 + 1, b1), (z1 + 1, c1)),
        ////
        ((x1 + 1, a1), (b0, y0 - 1), (c0, z0 - 1)),
        ((x1 + 1, a1), (b0, y0 - 1), (z0, z1)),
        ((x1 + 1, a1), (b0, y0 - 1), (z1 + 1, c1)),
        //
        ((x1 + 1, a1), (y0, y1), (c0, z0 - 1)),
        ((x1 + 1, a1), (y0, y1), (z0, z1)),
        ((x1 + 1, a1), (y0, y1), (z1 + 1, c1)),
        //
        ((x1 + 1, a1), (y1 + 1, b1), (c0, z0 - 1)),
        ((x1 + 1, a1), (y1 + 1, b1), (z0, z1)),
        ((x1 + 1, a1), (y1 + 1, b1), (z1 + 1, c1)),
    ]
    .into_iter()
    .filter_map(|((start0, end0), (start1, end1), (start2, end2))| {
        (start0 <= end0 && start1 <= end1 && start2 <= end2).then_some((
            (start0, end0),
            (start1, end1),
            (start2, end2),
        ))
    })
    .collect()
}
