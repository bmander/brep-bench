//! The prolate spheroid (x² + y²)/16 + z²/100 ≤ 1, hollowed by the kernel's closed shell to a wall
//! `thickness` thick. Past 8/5, the radius of curvature at its tips, the cavity ends in two points on
//! the axis. The spheroid is its half section, the ellipse's arc from the lowest point to the highest
//! and the axis between them, revolved.
use crate::params::param;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_ellipse_arc, make_line, offset_shell_closed, revolve_profile_brep, BrepSolid};
use std::f64::consts::{FRAC_PI_2, TAU};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (o, x, z) = (p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let half = [
        make_ellipse_arc(o, x, z, 4.0, 10.0, -FRAC_PI_2, FRAC_PI_2)?,
        make_line(p(0.0, 0.0, 10.0), p(0.0, 0.0, -10.0))?,
    ];
    let spheroid = revolve_profile_brep(&half, o, z, TAU)?;
    Ok(offset_shell_closed(&spheroid, param("thickness", 2.0))?.solid)
}
