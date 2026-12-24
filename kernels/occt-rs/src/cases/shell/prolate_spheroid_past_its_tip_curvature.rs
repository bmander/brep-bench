//! A spheroid shelled by offsetting and trimming its meridian before revolution.

use crate::helpers::*;
use crate::sweep::outward;
use crate::Refusal;
use occt_approx2::approx_curve::ApproxCurve3d;
use occt_brepadaptor::CurveAdaptor;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::adaptor::GeomAdaptorCurve;
use occt_geom::{
    Curve, Ellipse, GeomCurve, HCurve, HSurface, OffsetCurve, Plane, Shape as Continuity, Surface,
    TrimmedCurve,
};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// The solid turned about z by the region between `arc` (in the xz half-plane x >= 0) and the
/// chord joining its ends on the axis.
fn turned(arc: &HCurve, first: f64, last: f64) -> Result<Shape, Refusal> {
    let (a, b) = (arc.value(first)?, arc.value(last)?);
    let edges = [
        MakeEdge::curve_params(arc, first, last)?.edge()?.clone(),
        MakeEdge::from_points(&b, &a)?.edge()?.clone(),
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

pub fn build() -> Result<Shape, Refusal> {
    let t = param_f64("thickness", 2.0);
    let meridian: HCurve = Arc::new(Curve::Ellipse(Ellipse::new(
        Ax2::new(Pnt::new(0.0, 0.0, 0.0), Dir::DY, Dir::DZ)?,
        10.0,
        4.0,
    )?));
    let outside = turned(&meridian, 0.0, PI)?;

    // After the focal event the inward parallel crosses the axis before
    // the pole. Keep only its first, non-folded branch, approximated as a
    // B-spline since STEP has no offset-of-ellipse entity.
    let start = ((100.0 - (2.5 * t).powi(2)) / 84.0).sqrt().min(1.0).acos();
    let parallel: HCurve = Arc::new(Curve::Offset(OffsetCurve::new(meridian, -t, Dir::DY, false)?));
    let branch: HCurve =
        Arc::new(Curve::Trimmed(TrimmedCurve::new(parallel, start, PI - start, true, true)?));
    let adaptor = CurveAdaptor::from(GeomAdaptorCurve::new(&branch)?);
    let fit = ApproxCurve3d::new(&adaptor, 1e-9, Continuity::C2, 100, 14).map_err(|e| Refusal(e.to_string()))?;
    let Some(curve) = fit.curve().filter(|_| fit.is_done()) else {
        return Err("could not convert the trimmed inner parallel to a B-spline".into());
    };
    let (f, l) = (curve.first_parameter(), curve.last_parameter());
    let inner: HCurve = Arc::new(Curve::BSpline(curve.clone()));
    cut(&outside, &turned(&inner, f, l)?)
}
