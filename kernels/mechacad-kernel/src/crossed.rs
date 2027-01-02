//! The two tumbled tori of the cases that cross them.
use mechacad_kernel::{Build, Placement, ops::wire::CompoundRotation};

/// The torus turned by 0.7t about the upright line and by -t about the leaning one, t from -100 to
/// 100 degrees; or by +t about the leaning one, which is -t about the same line pointing the
/// other way.
pub fn tumbled(p: Placement, back: bool) -> Build {
    let [x, z, a, h, tilt, lean, speed, span, r, t] =
        [3., 2., 2., 0.7071, 45f64, 20f64, 0.7, 100f64, 1., 0.22];
    let roll = span.to_radians();
    let (s, c) = tilt.to_radians().sin_cos();
    let (u, v) = lean.to_radians().sin_cos();
    let why = if back {
        "the kernel's sweep of a ring under two turns needs the second line to lead toward +x for a \
         turn by -t; for the turn by +t it leads the other way"
    } else {
        "before its sweep of a ring under two turns, the kernel has to show that the circle through \
         the tube's centers sweeps a regular surface, and can't for this motion"
    };
    let sweep = CompoundRotation {
        z_axis: [a, 0.],
        x_axis: [h * c, h * s],
        speed,
        travel: [-roll, roll],
    }
    .sweep_ring_about(
        [x, 0., z],
        r,
        t,
        0.,
        [v, u * c, u * s].map(|w| if back { -w } else { w }),
        p,
    );
    crate::because(why, sweep)
}
