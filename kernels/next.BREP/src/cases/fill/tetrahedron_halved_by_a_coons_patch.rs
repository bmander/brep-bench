//! The half of the tetrahedron A (10, 10, 10), B (10, −10, −10), C (−10, 10, −10), D (−10, −10, 10)
//! below the Coons patch of its edges AB, BD, DC and CA: the patch is the kernel's bilinearly blended
//! one (`coons_bilinear`), the triangles ABC and BCD are flat faces bounded by their edges, and the
//! three are joined into the solid they bound (`solid_from_sheets`).
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{coons_bilinear, face_from_surface, face_from_surface_trimmed, make_plane, solid_from_sheets, BrepSolid, Vec3};

/// The flat face with these three corners, in a square of its plane that holds it.
fn triangle(corners: [Vec3; 3]) -> Result<BrepSolid, Refusal> {
    let along = corners[1].sub(corners[0]);
    let side = along.length();
    let u = along.scale(1.0 / side);
    let across = corners[2].sub(corners[0]);
    let v = across.sub(u.scale(across.dot(u))).normalized()?;
    let plane = make_plane(corners[0].sub(u.scale(side)).sub(v.scale(side)), u, v, 3.0 * side, 3.0 * side)?;
    Ok(face_from_surface_trimmed(&plane, &[polygon(&corners)?])?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let (a, b) = (p(10.0, 10.0, 10.0), p(10.0, -10.0, -10.0));
    let (c, d) = (p(-10.0, 10.0, -10.0), p(-10.0, -10.0, 10.0));
    let edges: [_; 4] = polygon(&[a, b, d, c])?.try_into().map_err(|_| "not four edges")?;
    let patch = coons_bilinear(edges).map_err(|e| format!("no Coons patch: {e:?}"))?;
    let sheets = [face_from_surface(&patch)?, triangle([a, b, c])?, triangle([b, c, d])?];
    Ok(solid_from_sheets(&sheets, 1e-7)?)
}
