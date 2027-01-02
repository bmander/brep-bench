//! The annulus with a bowed wall that several cases start from.
use mechacad_kernel::{
    Build, Placement, Refusal,
    ops::{Axis, Profile, Segment, revolve},
};

type Pole = [f64; 3];
/// The cubic B-spline through no more than its ends, with five controls on
/// clamped uniform knots, as two Bézier spans.
pub fn bspline(p: [[f64; 2]; 5]) -> Vec<Pole> {
    let mid = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
    let [a, b] = [mid(p[1], p[2]), mid(p[2], p[3])];
    [p[0], p[1], a, mid(a, b), b, p[3], p[4]]
        .map(|[x, y]| [x, y, 1.])
        .to_vec()
}
/// Controls (radius, height) of the wall given by five control points.
pub fn drawn() -> Vec<Pole> {
    bspline([[3., 0.], [3.35, 1.], [3.4, 2.], [3.35, 3.], [3., 4.]])
}
/// The same of the wall of radius 3.4 - 0.05 |z - 2|³.
pub fn through() -> Vec<Pole> {
    let r = [3., 3.4, 3.4, 3.4, 3.4, 3.4, 3.];
    (r.iter().enumerate())
        .map(|(i, &r)| [r, i as f64 * 2. / 3., 1.])
        .collect()
}
pub fn annulus(p: Placement, wall: Vec<Pole>) -> Build {
    let plane = p.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let edges = vec![
        Segment::line([2., 0.], [3., 0.]),
        Segment::spline(3, wall),
        Segment::line([3., 4.], [2., 4.]),
        Segment::line([2., 4.], [2., 0.]),
    ];
    revolve(&Profile::new(plane, edges)?, Axis::Y, std::f64::consts::TAU)
}
/// The cubic polynomial y(x) through four points, from the first to the last.
pub fn cubic(points: [[f64; 2]; 4]) -> Vec<Pole> {
    let [a, d] = [points[0][0], points[3][0]];
    // The product of its arguments (t - t_i), blossomed at the parameters that
    // give the controls.
    let t = points.map(|p| (p[0] - a) / (d - a));
    (0..4)
        .map(|k| {
            let y = (0..4)
                .map(|i| {
                    let o: Vec<f64> = (0..4).filter(|&j| j != i).map(|j| t[j]).collect();
                    let at = |m: usize| if m < k { 1. } else { 0. };
                    let orders = [
                        [0, 1, 2],
                        [0, 2, 1],
                        [1, 0, 2],
                        [1, 2, 0],
                        [2, 0, 1],
                        [2, 1, 0],
                    ];
                    let top: f64 = (orders.iter())
                        .map(|s| (0..3).map(|m| at(m) - o[s[m]]).product::<f64>())
                        .sum();
                    let low: f64 = o.iter().map(|o| t[i] - o).product();
                    points[i][1] * top / 6. / low
                })
                .sum();
            [a + (d - a) * k as f64 / 3., y, 1.]
        })
        .collect()
}
pub fn reversed(mut row: Vec<Pole>) -> Vec<Pole> {
    row.reverse();
    row
}
/// The annulus with the spline-sided fin on it.
pub fn finned(p: Placement) -> Build {
    let side = |s: f64| {
        cubic([
            [2.5, 0.3 * s],
            [3.5, 0.45 * s],
            [4.5, 0.45 * s],
            [5., 0.3 * s],
        ])
    };
    let edges = vec![
        Segment::spline(3, side(-1.)),
        Segment::line([5., -0.3], [5., 0.3]),
        Segment::spline(3, reversed(side(1.))),
        Segment::line([2.5, 0.3], [2.5, -0.3]),
    ];
    let fin =
        mechacad_kernel::ops::extrude(&Profile::new(p.at([0., 0., 1.])?, edges)?, [0., 0., 2.])?;
    let wall = annulus(p, through())?;
    crate::solid_in::combine(&wall, &fin, mechacad_kernel::Boolean::Union)
}
/// The four edges where its sides meet the wall: two, or their pieces.
pub fn roots(
    part: &mechacad_kernel::ImportedSolid,
) -> Result<Vec<mechacad_kernel::EdgeRef<'_>>, Refusal> {
    let on = |p: [f64; 3]| {
        let r = 3.4 - 0.05 * (p[2] - 2.).abs().powi(3);
        (p[0].hypot(p[1]) - r).abs() < 1e-6 && p[1].abs() > 0.2 && p[1].abs() < 0.6 && p[0] > 2.5
    };
    let found: Vec<_> = (part.edges())
        .filter(|e| {
            let [a, b] = e.ends();
            on(a) && on(b) && (a[1] - b[1]).abs() < 0.3 && (a[2] - b[2]).abs() > 1e-3
        })
        .collect();
    if found.is_empty() {
        Err(Refusal::InvalidInput)
    } else {
        Ok(found)
    }
}
