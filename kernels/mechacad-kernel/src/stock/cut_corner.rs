use mechacad_kernel::{Build, Placement, Point};

/// A box with one corner cut off, by its corners and the outward loops of its faces.
pub fn cut_corner(p: Placement, [x, y, z]: Point, [a, b, c]: Point) -> Build {
    p.convex_polyhedron(
        &[
            [a, 0., 0.],
            [0., b, 0.],
            [0., 0., c],
            [x, 0., 0.],
            [0., y, 0.],
            [0., 0., z],
            [x, y, 0.],
            [x, 0., z],
            [0., y, z],
            [x, y, z],
        ],
        &[
            &[0, 2, 1],
            &[0, 1, 4, 6, 3],
            &[0, 3, 7, 5, 2],
            &[1, 2, 5, 8, 4],
            &[3, 6, 9, 7],
            &[4, 8, 9, 6],
            &[5, 7, 9, 8],
        ],
    )
}
