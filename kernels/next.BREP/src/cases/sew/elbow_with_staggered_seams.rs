//! A hollow pipe elbow, its centreline the circle of radius 20 about the z axis through the angle
//! φ = 2π − `gap`, its tube radii 3 and 4, sewn from its faces. Each sheet is eight patches of its
//! torus: up to φ/2 split round the tube at the quarters, past it at the quarters turned by 45°, so
//! that the two halves' edges meet end to middle. Each end is one flat ring whose two circles start
//! at 22.5°. Every face is made on its own surface and the eighteen are joined by where their edges
//! lie (`solid_from_sheets`).
use crate::params::param;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{
    face_from_surface, face_from_surface_trimmed, make_arc, make_plane, make_revolution,
    solid_from_sheets, BrepSolid, Vec3,
};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI, TAU};

pub fn build() -> Result<BrepSolid, Refusal> {
    let phi = TAU - param("gap", 0.001);
    let (o, z) = (p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    // the direction out from the axis at the angle u; the tube there is about 20 of it
    let out = |u: f64| -> Vec3 { p(u.cos(), u.sin(), 0.0) };
    let mut sheets = Vec::new();
    for q in [3.0, 4.0] {
        for (u, first) in [(0.0, 0.0), (0.5 * phi, FRAC_PI_4)] {
            for j in 0..4 {
                let v = first + j as f64 * FRAC_PI_2;
                let arc = make_arc(out(u).scale(20.0), out(u), z, q, v, v + FRAC_PI_2)?;
                sheets.push(face_from_surface(&make_revolution(o, z, &arc, 0.5 * phi)?)?);
            }
        }
    }
    for u in [0.0, phi] {
        let centre = out(u).scale(20.0);
        let plane = make_plane(centre.add(out(u).scale(-5.0)).add(z.scale(-5.0)), out(u), z, 10.0, 10.0)?;
        let circle = |q: f64| -> Result<_, String> {
            Ok(vec![make_arc(centre, out(u), z, q, FRAC_PI_8, FRAC_PI_8 + PI)?,
                make_arc(centre, out(u), z, q, FRAC_PI_8 + PI, FRAC_PI_8 + TAU)?])
        };
        let hole = circle(3.0)?.iter().rev().map(|arc| arc.reversed()).collect::<Result<Vec<_>, _>>()?;
        sheets.push(face_from_surface_trimmed(&plane, &[circle(4.0)?, hole])?);
    }
    Ok(solid_from_sheets(&sheets, 1e-7)?)
}
