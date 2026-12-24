//! Thicken a catenoid with two normal offsets of its meridian.

use crate::helpers::*;
use crate::sweep::outward;
use crate::Refusal;
use occt_approx::points_to_bspline::{approximate_with_parameters, curve3d, Shape as ApproxShape};
use occt_approx2::approx_curve::ApproxCurve3d;
use occt_brepadaptor::CurveAdaptor;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::adaptor::GeomAdaptorCurve;
use occt_geom::{Curve, GeomCurve, HCurve, HSurface, OffsetCurve, Plane, Shape as Continuity, Surface};
use occt_gp::{gp, Ax3, Dir, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::TAU;
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    // Fit only the supplied catenary. Both offset curves are made by the kernel.
    let mut points = Vec::with_capacity(65);
    let mut params = Vec::with_capacity(65);
    for i in 0..65 {
        let u = i as f64 / 32.0 - 1.0;
        points.push([4.0 * u.cosh(), 0.0, 4.0 * u]);
        params.push(u);
    }
    let fitted = approximate_with_parameters(&points, &params, 8, 12, ApproxShape::C2, 1e-10)
        .map_err(|e| Refusal(e.to_string()))?
        .ok_or_else(|| Refusal("could not fit the catenary".into()))?;
    let mid: HCurve = Arc::new(Curve::BSpline(curve3d(&fitted).map_err(|e| Refusal(e.to_string()))?));

    let parallel = |distance: f64| -> Result<HCurve, Refusal> {
        let offset: HCurve =
            Arc::new(Curve::Offset(OffsetCurve::new(mid.clone(), distance, Dir::DY, false)?));
        let adaptor = CurveAdaptor::from(GeomAdaptorCurve::new(&offset)?);
        let fit = ApproxCurve3d::new(&adaptor, 1e-9, Continuity::C2, 80, 14).map_err(|e| Refusal(e.to_string()))?;
        match fit.curve().filter(|_| fit.is_done()) {
            Some(c) => Ok(Arc::new(Curve::BSpline(c.clone()))),
            None => Err("could not approximate the catenary's normal offset for STEP".into()),
        }
    };
    let inner = parallel(0.5)?;
    let outer = parallel(-0.5)?;
    let ends = |c: &HCurve| -> Result<(Pnt, Pnt), Refusal> {
        Ok((c.value(c.first_parameter())?, c.value(c.last_parameter())?))
    };
    let (i0, i1) = ends(&inner)?;
    let (o0, o1) = ends(&outer)?;
    let edges = [
        MakeEdge::curve(&outer)?.edge()?.clone(),
        MakeEdge::from_points(&o1, &i1)?.edge()?.clone(),
        MakeEdge::curve(&inner)?.edge()?.clone(),
        MakeEdge::from_points(&i0, &o0)?.edge()?.clone(),
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let xz: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, 0.0),
        D::NY,
        D::X,
    ))));
    let face = MakeFace::surface_wire(&xz, &wire, true)?.face_result()?.clone();
    outward(&revolve(face.as_shape(), gp::OZ, TAU)?)
}
