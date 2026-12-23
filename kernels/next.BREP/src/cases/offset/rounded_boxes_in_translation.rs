//! Every position of the centre of the 5 × 3 × 2 box along (u, v, w), grown by 1/2, at which it meets
//! the 8 × 6 × 4 box about the origin, grown by 1. Both are symmetric about their centres, so it is the
//! sum of the two boxes grown by 3/2: the hull of the sums of their corners (`convex_hull_brep`), and
//! the kernel's parallel body of that at 3/2.
use crate::solids::offset::parallel;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{convex_hull_brep, BrepSolid, Vec3};

pub fn build() -> Result<BrepSolid, Refusal> {
    let ninth = |x: f64, y: f64, z: f64| p(x / 9.0, y / 9.0, z / 9.0);
    let first = [p(8.0, 0.0, 0.0), p(0.0, 6.0, 0.0), p(0.0, 0.0, 4.0)];
    let second = [
        ninth(1.0, 8.0, -4.0).scale(5.0), ninth(8.0, 1.0, 4.0).scale(3.0),
        ninth(4.0, -4.0, -7.0).scale(2.0),
    ];
    let corners = |sides: &[Vec3; 3]| -> Vec<Vec3> {
        (0..8)
            .map(|i| (0..3).fold(p(0.0, 0.0, 0.0), |at, k| {
                at.add(sides[k].scale(if i >> k & 1 == 1 { 0.5 } else { -0.5 }))
            }))
            .collect()
    };
    let sums: Vec<Vec3> = corners(&first).iter()
        .flat_map(|a| corners(&second).into_iter().map(move |b| a.add(b)))
        .collect();
    Ok(parallel(&convex_hull_brep(&sums)?, 1.5)?)
}
