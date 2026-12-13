use num_traits::{ConstOne, Num};

pub type _1d<T> = (T, T);
pub type _2d<T> = (_1d<T>, _1d<T>);
pub type _3d<T> = (_1d<T>, _1d<T>, _1d<T>);

pub fn try_intersect_1d<T>((a0, a1): _1d<T>, (b0, b1): _1d<T>) -> Option<_1d<T>>
where
    T: Num + Ord,
{
    if b1 < a0 || b0 > a1 {
        None
    } else {
        Some((a0.max(b0), a1.min(b1)))
    }
}

/// assume a and b is intersected and a contains b
pub fn cut_1d<T>((a0, a1): _1d<T>, (b0, b1): _1d<T>) -> Vec<_1d<T>>
where
    T: Num + Ord + ConstOne + Copy,
{
    [
        (a0, b0 - T::ONE),
        // (b0, b1),
        (b1 + T::ONE, a1),
    ]
    .into_iter()
    .filter_map(|(start, end)| (start <= end).then_some((start, end)))
    .collect()
}

pub fn try_intersect_2d<T>((a, b): _2d<T>, (x, y): _2d<T>) -> Option<_2d<T>>
where
    T: Num + Ord,
{
    match (try_intersect_1d(a, x), try_intersect_1d(b, y)) {
        (Some(d), Some(e)) => Some((d, e)),
        _ => None,
    }
}

/// assume a and b is intersected and a contains b
pub fn cut_2d<T>(((a0, a1), (b0, b1)): _2d<T>, ((x0, x1), (y0, y1)): _2d<T>) -> Vec<_2d<T>>
where
    T: Num + Ord + ConstOne + Copy,
{
    [
        ((a0, x0 - T::ONE), (b0, y0 - T::ONE)),
        ((a0, x0 - T::ONE), (y0, y1)),
        ((a0, x0 - T::ONE), (y1 + T::ONE, b1)),
        ((x0, x1), (b0, y0 - T::ONE)),
        // ((x0, x1), (y0, y1)),
        ((x0, x1), (y1 + T::ONE, b1)),
        ((x1 + T::ONE, a1), (b0, y0 - T::ONE)),
        ((x1 + T::ONE, a1), (y0, y1)),
        ((x1 + T::ONE, a1), (y1 + T::ONE, b1)),
    ]
    .into_iter()
    .filter_map(|((start0, end0), (start1, end1))| {
        (start0 <= end0 && start1 <= end1).then_some(((start0, end0), (start1, end1)))
    })
    .collect()
}

pub fn try_intersect_3d<T>((a, b, c): _3d<T>, (x, y, z): _3d<T>) -> Option<_3d<T>>
where
    T: Num + Ord,
{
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
pub fn cut_3d<T>(
    ((a0, a1), (b0, b1), (c0, c1)): _3d<T>,
    ((x0, x1), (y0, y1), (z0, z1)): _3d<T>,
) -> Vec<_3d<T>>
where
    T: Num + Ord + ConstOne + Copy,
{
    [
        ////
        ((a0, x0 - T::ONE), (b0, y0 - T::ONE), (c0, z0 - T::ONE)),
        ((a0, x0 - T::ONE), (b0, y0 - T::ONE), (z0, z1)),
        ((a0, x0 - T::ONE), (b0, y0 - T::ONE), (z1 + T::ONE, c1)),
        //
        ((a0, x0 - T::ONE), (y0, y1), (c0, z0 - T::ONE)),
        ((a0, x0 - T::ONE), (y0, y1), (z0, z1)),
        ((a0, x0 - T::ONE), (y0, y1), (z1 + T::ONE, c1)),
        //
        ((a0, x0 - T::ONE), (y1 + T::ONE, b1), (c0, z0 - T::ONE)),
        ((a0, x0 - T::ONE), (y1 + T::ONE, b1), (z0, z1)),
        ((a0, x0 - T::ONE), (y1 + T::ONE, b1), (z1 + T::ONE, c1)),
        ////
        ((x0, x1), (b0, y0 - T::ONE), (c0, z0 - T::ONE)),
        ((x0, x1), (b0, y0 - T::ONE), (z0, z1)),
        ((x0, x1), (b0, y0 - T::ONE), (z1 + T::ONE, c1)),
        //
        ((x0, x1), (y0, y1), (c0, z0 - T::ONE)),
        // ((x0, x1), (y0, y1), (z0, z1)),
        ((x0, x1), (y0, y1), (z1 + T::ONE, c1)),
        //
        ((x0, x1), (y1 + T::ONE, b1), (c0, z0 - T::ONE)),
        ((x0, x1), (y1 + T::ONE, b1), (z0, z1)),
        ((x0, x1), (y1 + T::ONE, b1), (z1 + T::ONE, c1)),
        ////
        ((x1 + T::ONE, a1), (b0, y0 - T::ONE), (c0, z0 - T::ONE)),
        ((x1 + T::ONE, a1), (b0, y0 - T::ONE), (z0, z1)),
        ((x1 + T::ONE, a1), (b0, y0 - T::ONE), (z1 + T::ONE, c1)),
        //
        ((x1 + T::ONE, a1), (y0, y1), (c0, z0 - T::ONE)),
        ((x1 + T::ONE, a1), (y0, y1), (z0, z1)),
        ((x1 + T::ONE, a1), (y0, y1), (z1 + T::ONE, c1)),
        //
        ((x1 + T::ONE, a1), (y1 + T::ONE, b1), (c0, z0 - T::ONE)),
        ((x1 + T::ONE, a1), (y1 + T::ONE, b1), (z0, z1)),
        ((x1 + T::ONE, a1), (y1 + T::ONE, b1), (z1 + T::ONE, c1)),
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
