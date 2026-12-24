//! A rod threaded by a wheel whose section is an ellipse.

use crate::helpers::cylinder_z;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::GeomCurve;
use occt_geom::{Curve, Ellipse, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt};
use occt_prim::revol::MakeRevol;
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let lead = 30.0;
    let h = (2.0 * PI * 4.75 / lead).atan();
    let center = Pnt::new(10.5, 0.0, 0.0);
    let axis_dir = Dir::new(0.0, h.cos(), -h.sin())?;
    // The meridian half-ellipse in the plane through the wheel's axis and +x: semi-axis 6 along
    // x (the rim), 1.5 along the wheel's axis.
    let normal = Dir::new(0.0, h.sin(), h.cos())?;
    let frame = Ax2::new(center, normal, Dir::new(1.0, 0.0, 0.0)?)?;
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&frame))));
    // major semi-axis 6 toward the rod (x), minor 1.5 along normal × x, the wheel's axis
    let el = Arc::new(Curve::Ellipse(Ellipse::new(frame, 6.0, 1.5)?));
    let arc = MakeEdge::curve_params(&el, -FRAC_PI_2, FRAC_PI_2)?
        .edge()?
        .clone();
    let p0 = el.value(-FRAC_PI_2)?;
    let p1 = el.value(FRAC_PI_2)?;
    let back = MakeEdge::from_points(&p1, &p0)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[arc, back])?.wire()?.clone();
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    let wheel = MakeRevol::full(face.as_shape(), &Ax1::new(center, axis_dir), true)?
        .shape()
        .clone();
    let rod = cylinder_z(5.0, 20.0)?;
    let screw_axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(
        &rod,
        &wheel,
        &Motion::screw(screw_axis, lead),
        (-90f64).to_radians(),
        330f64.to_radians(),
    )?)
}
