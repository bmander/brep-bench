//! A straight bevel gear's tooth space cut by its pinion.
//!
//! occt-envelope's polyhedral sweep: the pinion's tooth is a frustum of a pyramid (a convex
//! polyhedron), so the solid it fills under the two turns is built from its face, edge and
//! vertex sheets in closed form (see `tumbling_cube.rs`), then cut from the blank of revolution.

use crate::helpers::{cut, polygon_face, revolve};
use crate::Refusal;
use occt_envelope::poly::Polyhedron;
use occt_envelope::{sweep_polyhedron, CompoundMotion};
use occt_gp::{Ax1, Dir, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn mul(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn build() -> Result<Shape, Refusal> {
    let r5 = 5f64.sqrt();
    let g = [2.0 / r5, 0.0, 1.0 / r5];
    let d = [-1.0 / r5, 0.0, 2.0 / r5];
    let y = [0.0, 1.0, 0.0];
    let s_out = 15.0 * r5;
    // the blank: the quadrilateral s·g + u·d turned about z
    let at = |s: f64, u: f64| add(mul(g, s), mul(d, u));
    let corners = [at(s_out, -2.0), at(s_out, 6.0), at(s_out - 10.0, 6.0), at(s_out - 10.0, -2.0 * (s_out - 10.0) / s_out)];
    let section: Vec<Pnt> = corners.iter().map(|c| Pnt::new(c[0], 0.0, c[2])).collect();
    let blank = revolve(&polygon_face(&section)?.into_shape(), Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ), 2.0 * PI)?;
    // the tooth: the pyramid with apex O over the trapezoid P + u·d + w·y (|u| ≤ 2.5,
    // |w| ≤ π/2 − u·tan 20°) in the plane square to g through P = 15√5·g, cut off square to g
    // at 15√5 − 12 and 15√5 + 2
    let p = mul(g, s_out);
    let tan = 20f64.to_radians().tan();
    let trapezoid: Vec<[f64; 3]> = [(2.5, -1.0), (2.5, 1.0), (-2.5, 1.0), (-2.5, -1.0)]
        .iter()
        .map(|&(u, sw)| add(add(p, mul(d, u)), mul(y, sw * (PI / 2.0 - u * tan))))
        .collect();
    // a corner of the trapezoid carried along its ray from O to distance s along g
    let ray = |c: [f64; 3], s: f64| mul(c, s / s_out);
    let near: Vec<[f64; 3]> = trapezoid.iter().map(|&c| ray(c, s_out - 12.0)).collect();
    let far: Vec<[f64; 3]> = trapezoid.iter().map(|&c| ray(c, s_out + 2.0)).collect();
    let mut loops = vec![near.clone(), far.clone()];
    for i in 0..4 {
        let j = (i + 1) % 4;
        loops.push(vec![near[i], near[j], far[j], far[i]]);
    }
    let tooth = Polyhedron::from_loops(&loops).map_err(|e| Refusal(format!("the tooth: {e}")))?;
    // seen from the blank: turned by t about x, then by t/2 about z
    let motion = CompoundMotion::new().turn([0.0; 3], [1.0, 0.0, 0.0], 1.0).turn([0.0; 3], [0.0, 0.0, 1.0], 0.5);
    let a = 60f64.to_radians();
    let swept = sweep_polyhedron(&tooth, &motion, -a, a)?;
    cut(&blank, &swept)
}
