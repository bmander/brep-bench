//! A disc of radius 1 swept square to the trefoil C(t) = 10(4 cos 2t, 4 sin 2t, 3 cos 3t)/(5 − 3 sin 3t)
//! and closed on itself, with no ends. The centreline is exact: over each sixth of the turn it is a
//! rational Bézier curve of degree 6, its three coordinates and its denominator trigonometric
//! polynomials of degree 3 in t. The kernel's sweep along a closed chain carries the circle round.
use crate::solids::p;
use crate::solids::sweep::{circle, trigonometric_arc};
use crate::Refusal;
use brep_kernel::{sweep_profile_along_chain, BrepSolid, SectionPlacement, SweepPath};
use std::f64::consts::TAU;

pub fn build() -> Result<BrepSolid, Refusal> {
    let pieces = 6;
    let knot = |t: f64| {
        let (a, b) = (2.0 * t, 3.0 * t);
        [40.0 * a.cos(), 40.0 * a.sin(), 30.0 * b.cos(), 5.0 - 3.0 * b.sin()]
    };
    let at = |i: usize| TAU * i as f64 / pieces as f64;
    let path = (0..pieces).map(|i| trigonometric_arc(3, knot, at(i), at(i + 1))).collect::<Result<Vec<_>, _>>()?;
    let [start, _] = path[0].domain()?;
    let along = path[0].derivatives(start, 1)?[1].normalized()?;
    let side = along.cross(p(0.0, 0.0, 1.0)).normalized()?;
    let section = circle(path[0].evaluate(start)?, side, along.cross(side), 1.0)?;
    let path = SweepPath::new(path, vec![])?;
    Ok(sweep_profile_along_chain(&section, &path, 0.0, None, None, SectionPlacement::Rigid, "")?)
}
