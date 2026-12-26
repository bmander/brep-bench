//! A regular tetrahedron halved by the bilinearly blended Coons patch of four of its edges
//! (A→B→D→C→A), the half below the patch kept: the patch and the faces ABC and BCD, sewn.
//!
//! The patch is `GeomFill_BSplineCurves` in stretch style: OCCT's linearly blended Coons filling
//! (blending functions 1 − t and t, applied to the boundary curves' poles). OCCT's "Coons" style
//! blends with the cubic Hermite functions 1 − 3t² + 2t³ and 3t² − 2t³ instead, which makes a
//! different, flatter surface than the bilinearly blended patch the case asks for. With the four
//! edges straight, each of degree 1, the stretch filling is exactly the bilinear patch.

use crate::helpers::polygon_face;
use crate::sweep::sewn;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BSplineCurve, GeomSurface, HSurface, Surface};
use occt_geomfill::bspline_curves::GeomFillBSplineCurves;
use occt_geomfill::filling::FillingStyle;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::sync::Arc;

const S: f64 = 10.0;

fn line(a: Pnt, b: Pnt) -> Result<BSplineCurve, Refusal> {
    BSplineCurve::new(vec![a, b], vec![0.0, 1.0], vec![2, 2], 1, false)
        .map_err(|e| Refusal(format!("edge curve: {e:?}")))
}

pub fn build() -> Result<Shape, Refusal> {
    let a = Pnt::new(S, S, S);
    let b = Pnt::new(S, -S, -S);
    let c = Pnt::new(-S, S, -S);
    let d = Pnt::new(-S, -S, S);

    let fill = GeomFillBSplineCurves::from_4(
        &line(a, b)?,
        &line(b, d)?,
        &line(d, c)?,
        &line(c, a)?,
        FillingStyle::StretchStyle,
    )
    .map_err(|e| Refusal(format!("Coons filling: {e:?}")))?;
    let surf = fill
        .into_surface()
        .ok_or_else(|| Refusal("Coons filling made no surface".into()))?;
    let (u0, u1, v0, v1) = surf.bounds();
    let hs: HSurface = Arc::new(Surface::BSpline(surf));
    let patch = MakeFace::surface_bounds(&hs, u0, u1, v0, v1, 1e-7)?
        .face_result()?
        .clone();

    let abc = polygon_face(&[a, b, c])?;
    let bcd = polygon_face(&[b, c, d])?;
    sewn(&[patch.into_shape(), abc.into_shape(), bcd.into_shape()])
}
