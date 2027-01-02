//! The Reuleaux tetrahedron and Meissner's bodies, which several cases start from.
use mechacad_kernel::Placement;

/// The common part of four balls about the corners of a regular tetrahedron.
pub fn reuleaux(p: Placement, r: f64) -> mechacad_kernel::Build {
    let ball = p.sphere(r)?;
    let mut body = ball.clone();
    for c in [
        [r, 0., 0.],
        [r / 2., r * 3f64.sqrt() / 2., 0.],
        [r / 2., r * 3f64.sqrt() / 6., r * (2f64 / 3.).sqrt()],
    ] {
        let other = p.locate(c, &ball)?;
        body = crate::solid_in::combine(&body, other, mechacad_kernel::Boolean::Common)?;
    }
    Ok(body)
}
/// The common part of four balls about the corners of a regular tetrahedron,
/// with some of its edges replaced by those of lemons about them.
pub fn meissner(p: Placement, s: f64, round: [[usize; 2]; 3]) -> mechacad_kernel::Build {
    use mechacad_kernel::{
        Boolean::{Cut, Union},
        ops::{Axis, Profile, Segment, extrude, revolve},
    };
    let h = s * 3f64.sqrt() / 2.;
    let corners = [
        [0., 0., 0.],
        [s, 0., 0.],
        [s / 2., h, 0.],
        [s / 2., h / 3., s * (2f64 / 3.).sqrt()],
    ];
    let minus = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    // Across an edge the four faces make this angle.
    let angle = (1f64 / 3.).acos();
    let mut frames = vec![];
    for [i, j] in round {
        let (a, b) = (corners[i], corners[j]);
        let middle = [0, 1, 2].map(|k| (a[k] + b[k]) / 2.);
        // Away from one of the other corners, and on towards the other one's.
        let rest: Vec<usize> = (0..4).filter(|k| ![i, j].contains(k)).collect();
        let [u, v] = [rest[0], rest[1]].map(|k| minus(middle, corners[k]).map(|x| x / h));
        let along = minus(b, a).map(|x| x / s);
        let normal = cross(u, along);
        let normal = if dot(normal, v) > 0. {
            normal.map(|x| -x)
        } else {
            normal
        };
        frames.push(p.at(middle)?.oriented(normal, u)?)
    }
    let mut body = reuleaux(p, s)?;
    for f in &frames {
        // The wedge as a prism along the edge, past both of its ends.
        let foot = f
            .at([0., -s / 2. - 1., 0.])?
            .oriented([0., 1., 0.], [1., 0., 0.])?;
        let (sin, cos) = angle.sin_cos();
        let far = 2. * s;
        let wedge = Profile::polygon(foot, &[[0., 0.], [far, 0.], [far * cos, far * sin]])?;
        let wedge = extrude(&wedge, [0., 0., s + 2.])?;
        body = crate::solid_in::combine(&body, &wedge, Cut)?;
    }
    for f in &frames {
        let half = Profile::new(
            *f,
            vec![
                Segment::conic(
                    [[0., -s / 2.], [s / 12f64.sqrt(), 0.], [0., s / 2.]],
                    0.75f64.sqrt(),
                ),
                Segment::line([0., s / 2.], [0., -s / 2.]),
            ],
        )?;
        let lemon = revolve(&half, Axis::Y, angle)?;
        body = crate::solid_in::combine(&body, &lemon, Union)?;
    }
    Ok(body)
}
