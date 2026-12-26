//! A free-form surface finished by a ball-end mill in 41 three-axis raster passes.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_brepbuilder2::modifier::Transform;
use occt_geom::{BSplineCurve, Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt, Trsf, Vec3, D};
use occt_prim::revol::MakeRevol;
use occt_solidsweep::{sweep_cut_general, PathMotion, PathOrientation};
use occt_topo::{Edge, Shape};
use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};
use std::sync::Arc;

const RADIUS: f64 = 3.0;
const LENGTH: f64 = 30.0;

fn arc_edge(p1: Pnt, p2: Pnt, p3: Pnt) -> Result<Edge, Refusal> {
    let a = Vec3::from_points(&p1, &p2);
    let b = Vec3::from_points(&p1, &p3);
    let cross = a.crossed(&b);
    let denom = 2.0 * cross.square_magnitude();
    if denom <= 1e-24 {
        return Err("collinear points in arc".into());
    }
    let u = b
        .crossed(&cross)
        .multiplied(a.square_magnitude())
        .added(&cross.crossed(&a).multiplied(b.square_magnitude()))
        .divided(denom);
    let center = p1.translated(&u);
    let r = center.distance(&p1);
    let normal = Dir::from_vec(cross)?;
    let vx = Dir::from_vec(Vec3::from_points(&center, &p1))?;
    let ax2 = Ax2::new(center, normal, vx)?;
    let v3 = Vec3::from_points(&center, &p3);
    let cx = v3.dot(&Vec3::from_dir(ax2.x_direction()));
    let cy = v3.dot(&Vec3::from_dir(ax2.y_direction()));
    let mut ang = cy.atan2(cx);
    if ang <= 0.0 {
        ang += TAU;
    }
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
    Ok(MakeEdge::curve_params(&circ, 0.0, ang)?.edge()?.clone())
}

fn meridian_solid(points: &[(f64, f64)], arcs: &[(usize, (f64, f64))]) -> Result<Shape, Refusal> {
    let n = points.len();
    let mut edges = Vec::with_capacity(n);
    for k in 0..n {
        let a = Pnt::new(points[k].0, 0.0, points[k].1);
        let b = Pnt::new(points[(k + 1) % n].0, 0.0, points[(k + 1) % n].1);
        if let Some(&(_, mid)) = arcs.iter().find(|&&(idx, _)| idx == k) {
            let m = Pnt::new(mid.0, 0.0, mid.1);
            edges.push(arc_edge(a, m, b)?);
        } else {
            edges.push(MakeEdge::from_points(&a, &b)?.edge()?.clone());
        }
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let xz: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        gp::ORIGIN,
        D::NY,
        D::X,
    ))));
    let face = MakeFace::surface_wire(&xz, &wire, true)?
        .face_result()?
        .clone();
    Ok(MakeRevol::full(face.as_shape(), &gp::OZ, true)?.shape().clone())
}

fn ball(radius: f64, length: f64) -> Result<Shape, Refusal> {
    let middle = (radius * FRAC_1_SQRT_2, radius - radius * FRAC_1_SQRT_2);
    meridian_solid(
        &[(0.0, 0.0), (radius, radius), (radius, length), (0.0, length)],
        &[(0, middle)],
    )
}

/// The mill with its tip at `tip`.
fn placed(mill: &Shape, tip: Pnt) -> Result<Shape, Refusal> {
    let mut t = Trsf::new();
    t.set_translation(&Vec3::new(tip.x(), tip.y(), tip.z()));
    Ok(Transform::new(mill, &t, true)?.shape()?.clone())
}

fn polyline_motion(pts: &[Pnt]) -> Result<PathMotion, Refusal> {
    let n = pts.len();
    let knots: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let mut mults = vec![1i32; n];
    mults[0] = 2;
    mults[n - 1] = 2;
    let bsp = BSplineCurve::new(pts.to_vec(), knots, mults, 1, false)?;
    Ok(PathMotion::new(
        Arc::new(Curve::BSpline(bsp)),
        PathOrientation::Fixed,
    ))
}

fn surface_z(x: f64, y: f64) -> f64 {
    -5.0 + 4.0 * (PI * x / 50.0).sin() * (PI * y / 40.0).sin()
}

pub fn build() -> Result<Shape, Refusal> {
    let mut block = box_corners(Pnt::new(0.0, 0.0, -20.0), Pnt::new(100.0, 80.0, 0.0))?;
    let mill = ball(RADIUS, LENGTH)?;
    for j in 0..41 {
        let y = 2.0 * j as f64;
        let mut pts = Vec::with_capacity(23);
        for k in 0..23 {
            let i = if j % 2 == 0 { k } else { 22 - k };
            let x = -5.0 + 5.0 * i as f64;
            pts.push(Pnt::new(x, y, surface_z(x, y)));
        }
        let motion = polyline_motion(&pts)?;
        let start_mill = placed(&mill, pts[0])?;
        block = sweep_cut_general(
            &block,
            &start_mill,
            &motion,
            0.0,
            (pts.len() - 1) as f64,
        )
        .map_err(|e| Refusal(format!("pass {j}: {e}")))?;
    }
    Ok(block)
}
