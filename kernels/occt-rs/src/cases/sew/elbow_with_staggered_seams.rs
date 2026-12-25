//! Sew a split toroidal pipe wall with unmatched seam subdivisions at mid-bend.

use crate::helpers::*;
use crate::sweep::sewn;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface, ToroidalSurface};
use occt_gp::{Ax2, Ax3, Dir, Pnt};
use occt_topo::{Shape, Wire};
use std::f64::consts::PI;
use std::sync::Arc;

fn annulus(u: f64) -> Result<Shape, Refusal> {
    // With normal -e_phi the circle's second basis vector is +z at v=0.
    let (s, c) = u.sin_cos();
    let axes = Ax2::new(
        Pnt::new(20.0 * c, 20.0 * s, 0.0),
        Dir::new(s, -c, 0.0)?,
        Dir::new(c * (PI / 8.0).cos(), s * (PI / 8.0).cos(), (PI / 8.0).sin())?,
    )?;
    let rim = |r: f64| -> Result<Wire, Refusal> {
        let circle: HCurve = Arc::new(Curve::Circle(Circle::new(axes, r)?));
        Ok(MakeWire::from_edges(&[MakeEdge::curve(&circle)?.edge()?.clone()])?.wire()?.clone())
    };
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&axes))));
    let mut cap = MakeFace::surface_wire(&pl, &rim(4.0)?, true)?;
    cap.add(&Wire::from_shape_unchecked(rim(3.0)?.as_shape().reversed()))?;
    Ok(cap.face_result()?.clone().into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let end = 2.0 * PI - param_f64("gap", 0.001);
    let mut faces = vec![annulus(0.0)?, annulus(end)?.reversed()];
    for r in [3.0, 4.0] {
        let torus: HSurface = Arc::new(Surface::Torus(ToroidalSurface::new(Ax3::default(), 20.0, r)?));
        for (lo, hi, start) in [(0.0, end / 2.0, 0.0), (end / 2.0, end, PI / 4.0)] {
            for j in 0..4 {
                let v = start + j as f64 * PI / 2.0;
                let f = MakeFace::surface_bounds(&torus, lo, hi, v, v + PI / 2.0, 1e-8)?
                    .face_result()?
                    .clone()
                    .into_shape();
                faces.push(if r == 4.0 { f } else { f.reversed() });
            }
        }
    }
    sewn(&faces)
}
