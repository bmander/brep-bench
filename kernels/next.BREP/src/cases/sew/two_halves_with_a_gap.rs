//! The block 10 x 10 x 10 sewn from its two halves, `gap` apart at x = 5. The facing planes are
//! identified, so neither half's is a face of the block: the other five faces of each half are made
//! on their own planes and the ten are joined within the sewing tolerance (`solid_from_sheets`).
use crate::params::param;
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{face_from_surface_trimmed, make_plane, solid_from_sheets, BrepSolid, Vec3};

pub fn build() -> Result<BrepSolid, Refusal> {
    sew_halves(param("gap", 0.0000005))
}

/// The ten faces of the halves `gap` apart, sewn at the tolerance 1e-6, or the kernel's refusal.
pub fn sew_halves(gap: f64) -> Result<BrepSolid, Refusal> {
    let half_gap = 0.5 * gap;
    let mut sheets = Vec::new();
    // the rectangle at `o` with the sides `u` and `v`, its normal u x v
    let mut face = |o: Vec3, u: Vec3, v: Vec3| -> Result<(), Refusal> {
        let (l, w) = (u.length(), v.length());
        let plane = make_plane(o, u.scale(1.0 / l), v.scale(1.0 / w), l, w)?;
        sheets.push(face_from_surface_trimmed(&plane, &[polygon(&[o, o.add(u), o.add(u).add(v), o.add(v)])?])?);
        Ok(())
    };
    let (y, z) = (p(0.0, 10.0, 0.0), p(0.0, 0.0, 10.0));
    for (x0, x1) in [(0.0, 5.0 - half_gap), (5.0 + half_gap, 10.0)] {
        let (o, x) = (p(x0, 0.0, 0.0), p(x1 - x0, 0.0, 0.0));
        face(o, y, x)?;
        face(o.add(z), x, y)?;
        face(o, x, z)?;
        face(o.add(y), z, x)?;
    }
    face(p(0.0, 0.0, 0.0), z, y)?;
    face(p(10.0, 0.0, 0.0), y, z)?;
    Ok(solid_from_sheets(&sheets, 1e-6)?)
}
