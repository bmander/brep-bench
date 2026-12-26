//! Common idiomatic OCCT-Rust builders for brep-bench cases.

use crate::Refusal;
use occt_bop::{Common, Cut, Defeaturing, Fuse};
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_brepbuilder2::modifier::Transform;
use occt_fillet::{BlendSection, MakeChamfer, MakeFillet};
use occt_geom::{BezierCurve, Circle, Curve, GeomCurve, GeomSurface, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pln, Pnt, Pnt2d, Trsf, Vec3};
use occt_offset::{DraftAngle, JoinType, MakeOffset, MakeOffsetShape, MakeThickSolid, OffsetMode};
use occt_prim::api::{MakeBox, MakeOneAxis};
use occt_prim::prism::MakePrism;
use occt_prim::revol::MakeRevol;
use occt_shapeupgrade::UnifySameDomain;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp;
use occt_topo::{Edge, Face, IndexedMapOfShape, Shape, ShapeEnum, Wire};
use std::sync::Arc;

pub fn box_from_origin(dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    Ok(MakeBox::new(dx, dy, dz).solid()?.into_shape())
}

pub fn box_corners(p1: Pnt, p2: Pnt) -> Result<Shape, Refusal> {
    Ok(MakeBox::from_corners(&p1, &p2).solid()?.into_shape())
}

pub fn box_at(p: Pnt, dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    Ok(MakeBox::from_pnt(&p, dx, dy, dz).solid()?.into_shape())
}

pub fn box_axes(ax: Ax2, dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    Ok(MakeBox::from_axes(ax, dx, dy, dz).solid()?.into_shape())
}

pub fn cylinder(ax: Ax2, r: f64, h: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::cylinder_axes(ax, r, h).solid()?.into_shape())
}

pub fn cylinder_z(r: f64, h: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::cylinder(r, h).solid()?.into_shape())
}

pub fn sphere(center: Pnt, r: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::sphere_center(center, r).solid()?.into_shape())
}

pub fn cone(ax: Ax2, r1: f64, r2: f64, h: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::cone_axes(ax, r1, r2, h)?.solid()?.into_shape())
}

pub fn torus(ax: Ax2, r1: f64, r2: f64) -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::torus_axes(ax, r1, r2).solid()?.into_shape())
}

pub fn fuse(a: &Shape, b: &Shape) -> Result<Shape, Refusal> {
    let mut op = Fuse::new(a.clone(), b.clone());
    op.build();
    if !op.is_done() {
        return Err(Refusal("BOP Fuse not done".into()));
    }
    Ok(op.shape().clone())
}

pub fn cut(a: &Shape, b: &Shape) -> Result<Shape, Refusal> {
    let mut op = Cut::new(a.clone(), b.clone());
    op.build();
    if !op.is_done() {
        return Err(Refusal("BOP Cut not done".into()));
    }
    Ok(op.shape().clone())
}

pub fn common(a: &Shape, b: &Shape) -> Result<Shape, Refusal> {
    let mut op = Common::new(a.clone(), b.clone());
    op.build();
    if !op.is_done() {
        return Err(Refusal("BOP Common not done".into()));
    }
    Ok(op.shape().clone())
}

pub fn translate(s: &Shape, dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    let mut t = Trsf::new();
    t.set_translation(&Vec3::new(dx, dy, dz));
    let tr = Transform::new(s, &t, true)?;
    Ok(tr.shape()?.clone())
}

pub fn rotate(s: &Shape, axis: Ax1, angle_rad: f64) -> Result<Shape, Refusal> {
    let mut t = Trsf::new();
    t.set_rotation(&axis, angle_rad);
    let tr = Transform::new(s, &t, true)?;
    Ok(tr.shape()?.clone())
}

pub fn extrude(profile: &Shape, v: Vec3) -> Result<Shape, Refusal> {
    let p = MakePrism::new(profile, &v, false, true)?;
    Ok(p.shape.clone())
}

pub fn revolve(profile: &Shape, axis: Ax1, angle_rad: f64) -> Result<Shape, Refusal> {
    let r = MakeRevol::new(profile, &axis, angle_rad, true)?;
    Ok(r.shape().clone())
}

pub fn polygon_wire(pts: &[Pnt]) -> Result<Wire, Refusal> {
    let mut edges = Vec::with_capacity(pts.len());
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        let me = MakeEdge::from_points(&a, &b)?;
        edges.push(me.edge()?.clone());
    }
    let mw = MakeWire::from_edges(&edges)?;
    Ok(mw.wire()?.clone())
}

pub fn polygon_face(pts: &[Pnt]) -> Result<Face, Refusal> {
    if pts.len() < 3 {
        return Err("polygon needs >= 3 points".into());
    }
    // Newell normal for robust planar frame
    let mut nx = 0.0;
    let mut ny = 0.0;
    let mut nz = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        nx += (a.y() - b.y()) * (a.z() + b.z());
        ny += (a.z() - b.z()) * (a.x() + b.x());
        nz += (a.x() - b.x()) * (a.y() + b.y());
    }
    let dir = Dir::new(nx, ny, nz)?;
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(pts[0], dir)));
    let w = polygon_wire(pts)?;
    let mf = MakeFace::surface_wire(&pl, &w, true)?;
    Ok(mf.face_result()?.clone())
}

pub fn circle_wire(ax: Ax2, r: f64) -> Result<Wire, Refusal> {
    let c = Arc::new(Curve::Circle(Circle::new(ax, r)?));
    let me = MakeEdge::curve(&c)?;
    let mw = MakeWire::from_edges(&[me.edge()?.clone()])?;
    Ok(mw.wire()?.clone())
}

pub fn circle_face(ax: Ax2, r: f64) -> Result<Face, Refusal> {
    let w = circle_wire(ax, r)?;
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&ax))));
    let mf = MakeFace::surface_wire(&pl, &w, true)?;
    Ok(mf.face_result()?.clone())
}

pub fn all_edges(shape: &Shape) -> Vec<Edge> {
    let mut m = IndexedMapOfShape::new();
    top_exp::map_shapes(shape, ShapeEnum::Edge, &mut m);
    (1..=m.extent())
        .map(|i| Edge::from_shape_unchecked(m.find_key(i).clone()))
        .collect()
}

pub fn all_faces(shape: &Shape) -> Vec<Face> {
    let mut m = IndexedMapOfShape::new();
    top_exp::map_shapes(shape, ShapeEnum::Face, &mut m);
    (1..=m.extent())
        .map(|i| Face::from_shape_unchecked(m.find_key(i).clone()))
        .collect()
}

pub fn edge_midpoint(edge: &Edge) -> Option<Pnt> {
    let (Some(c), loc, f, l) = bt::curve(edge) else {
        return None;
    };
    let mut p = c.value(0.5 * (f + l)).ok()?;
    let tr = loc.transformation();
    p.transform(&tr);
    Some(p)
}

pub fn face_point(face: &Face) -> Option<Pnt> {
    let sp = occt_gprop::surface_properties(face.as_shape(), false).ok()?;
    Some(sp.centre_of_mass())
}

pub fn fillet_edges(shape: &Shape, edges: &[Edge], r: f64) -> Result<Shape, Refusal> {
    let mut f = MakeFillet::new(shape.clone());
    for e in edges {
        f.add_radius(r, e);
    }
    f.build();
    if !f.is_done() {
        return Err(Refusal(format!("MakeFillet could not round the edges: {:?}", f.last_error())));
    }
    Ok(f.shape()?.clone())
}

/// The one edge of `shape` whose midpoint satisfies `pred`.
pub fn edge_with_midpoint(shape: &Shape, pred: impl Fn(&Pnt) -> bool) -> Result<Edge, Refusal> {
    let found: Vec<Edge> = all_edges(shape)
        .into_iter()
        .filter(|e| !bt::degenerated(e) && edge_midpoint(e).is_some_and(|p| pred(&p)))
        .collect();
    match <[Edge; 1]>::try_from(found) {
        Ok([e]) => Ok(e),
        Err(v) => Err(Refusal(format!("expected 1 edge, found {}", v.len()))),
    }
}

/// `MakeFillet::add_section` on one edge: setback `d1` on `ref_face` (the edge's first face when
/// `None`) and `d2` on the other.
pub fn section_blend(
    shape: &Shape,
    edge: &Edge,
    section: BlendSection,
    d1: f64,
    d2: f64,
    ref_face: Option<&Face>,
) -> Result<Shape, Refusal> {
    let mut f = MakeFillet::new(shape.clone());
    f.add_section(section, d1, d2, edge, ref_face)?;
    f.build();
    if !f.is_done() {
        return Err(Refusal(format!("MakeFillet could not blend the edge: {:?}", f.last_error())));
    }
    Ok(f.shape()?.clone())
}

pub fn chamfer_edges(shape: &Shape, edges: &[Edge], d: f64) -> Result<Shape, Refusal> {
    let mut c = MakeChamfer::new(shape.clone());
    for e in edges {
        c.add_sym(d, e);
    }
    c.build();
    if !c.is_done() {
        return Err(Refusal("MakeChamfer not done".into()));
    }
    Ok(c.shape()?.clone())
}

pub fn thick_solid(
    shape: &Shape,
    closing_faces: &[Face],
    offset: f64,
    join: JoinType,
) -> Result<Shape, Refusal> {
    let mut ts = MakeThickSolid::new();
    ts.make_thick_solid_by_join(
        shape,
        closing_faces,
        offset,
        1e-5,
        OffsetMode::Skin,
        false,
        false,
        join,
        false,
    );
    if !ts.is_done() {
        return Err(Refusal("MakeThickSolid not done".into()));
    }
    Ok(ts.shape().clone())
}

pub fn offset_solid(shape: &Shape, offset: f64, join: JoinType) -> Result<Shape, Refusal> {
    let mut os = MakeOffsetShape::new();
    os.perform_by_join(
        shape,
        offset,
        1e-5,
        OffsetMode::Skin,
        false,
        false,
        join,
        false,
    );
    if !os.is_done() {
        return Err(Refusal("MakeOffsetShape not done".into()));
    }
    Ok(os.shape().clone())
}

pub fn unify(shape: &Shape) -> Result<Shape, Refusal> {
    let mut u = UnifySameDomain::from_shape(shape.clone(), true, true, false);
    u.build();
    Ok(u.shape().clone())
}

/// `solid` drilled along z, from `z0` to `z1`, by a hole of radius `r` about the line through (x, y).
pub fn drilled(solid: &Shape, x: f64, y: f64, r: f64, z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let axes = Ax2::from_pnt_dir(Pnt::new(x, y, z0), Dir::DZ);
    cut(solid, &cylinder(axes, r, z1 - z0)?)
}

/// The one face of `solid` through `pt`.
pub fn face_through(solid: &Shape, pt: Pnt) -> Result<Face, Refusal> {
    let mut found = Vec::new();
    for f in all_faces(solid) {
        let (Some(surf), loc) = bt::surface(&f) else {
            continue;
        };
        let pt_local = match loc.transformation().inverted() {
            Ok(inv) => pt.transformed(&inv),
            Err(_) => pt,
        };
        let mut sas = occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface::new(surf);
        let uv = sas.value_of_uv(pt_local, 1e-6);
        if sas.value(uv.x(), uv.y()).distance(&pt_local) < 1e-5 {
            // where the angle wraps, the point has a copy of itself one period on
            let turns = |periodic: bool, period: Option<f64>| match (periodic, period) {
                (true, Some(p)) => vec![0.0, p, -p],
                _ => vec![0.0],
            };
            let us = turns(sas.surface().is_u_periodic(), sas.surface().u_period().ok());
            let vs = turns(sas.surface().is_v_periodic(), sas.surface().v_period().ok());
            let inside = us.iter().any(|du| {
                vs.iter().any(|dv| {
                    let at = Pnt2d::new(uv.x() + du, uv.y() + dv);
                    let mut fc = occt_classify::brep_class::FaceClassifier::new();
                    fc.perform(&f, &at, 1e-5, false, 0.1).is_ok()
                        && matches!(fc.state(), occt_topo::State::In | occt_topo::State::On)
                })
            });
            if inside {
                found.push(f);
            }
        }
    }
    if found.len() == 1 {
        Ok(found.into_iter().next().unwrap())
    } else {
        Err(Refusal(format!(
            "expected 1 face through point, found {}",
            found.len()
        )))
    }
}

/// Remove `faces` from `shape` using native `occt_bop::Defeaturing`.
pub fn defeature(shape: &Shape, faces: &[Face]) -> Result<Shape, Refusal> {
    let mut def = Defeaturing::new();
    def.set_shape(shape.clone());
    def.add_faces_to_remove(faces.iter().cloned());
    def.set_run_parallel(false);
    def.build();
    if !def.is_done() {
        return Err(Refusal("Defeaturing not done".into()));
    }
    Ok(def.shape().clone())
}

/// Move individual faces of `shape` by signed normal offsets using native `occt_offset::MakeOffset`
/// with zero global offset and per-face `set_offset_on_face`.
pub fn move_faces(shape: &Shape, moves: &[(Face, f64)]) -> Result<Shape, Refusal> {
    let mut mk = MakeOffset::new();
    mk.initialize(
        shape,
        0.0,
        1e-7,
        OffsetMode::Skin,
        false,
        false,
        JoinType::Intersection,
        false,
        false,
    );
    for (face, delta) in moves {
        mk.set_offset_on_face(face, *delta);
    }
    mk.make_offset_shape();
    if !mk.is_done() {
        return Err(Refusal(format!("MakeOffset failed: {:?}", mk.error())));
    }
    Ok(mk.shape().clone())
}

/// Draft `faces` of `shape` by `degrees` about the neutral plane through `neutral` perpendicular
/// to `pull` using native `occt_offset::DraftAngle`.
pub fn draft_faces(
    shape: &Shape,
    faces: &[Face],
    degrees: f64,
    neutral: Pnt,
    pull: Dir,
) -> Result<Shape, Refusal> {
    if faces.is_empty() || degrees.abs() < 1e-12 {
        return Ok(shape.clone());
    }
    let pln = Pln::from_pnt_dir(neutral, pull);
    let mut da = DraftAngle::new(shape);
    for (k, face) in faces.iter().enumerate() {
        da.add(face, pull, degrees.to_radians(), pln, false);
        if !da.add_done() {
            return Err(Refusal(format!(
                "DraftAngle declined face {} of {}: {:?}",
                k + 1,
                faces.len(),
                da.status()
            )));
        }
    }
    da.build();
    if !da.is_done() {
        return Err(Refusal(format!(
            "DraftAngle build failed: {:?}",
            da.status()
        )));
    }
    da.shape()
        .map_err(|e| Refusal(format!("DraftAngle produced no shape: {e}")))
}

pub fn cyl_z(base: (f64, f64, f64), r: f64, h: f64) -> Result<Shape, Refusal> {
    cylinder(
        Ax2::from_pnt_dir(Pnt::new(base.0, base.1, base.2), Dir::DZ),
        r,
        h,
    )
}

pub fn frustum_z(base: (f64, f64, f64), r1: f64, r2: f64, h: f64) -> Result<Shape, Refusal> {
    cone(
        Ax2::from_pnt_dir(Pnt::new(base.0, base.1, base.2), Dir::DZ),
        r1,
        r2,
        h,
    )
}

pub fn edges_where<F: Fn(Pnt) -> bool>(solid: &Shape, pred: F) -> Vec<Edge> {
    all_edges(solid)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(&pred))
        .collect()
}

pub fn on_circle(center: (f64, f64, f64), radius: f64) -> impl Fn(Pnt) -> bool {
    move |q: Pnt| {
        let from_axis = (q.x() - center.0).hypot(q.y() - center.1);
        (q.z() - center.2).abs() < 1e-5 && (from_axis - radius).abs() < 1e-5
    }
}

pub fn middle_at(p: (f64, f64, f64)) -> impl Fn(Pnt) -> bool {
    let target = Pnt::new(p.0, p.1, p.2);
    move |m: Pnt| m.distance(&target) < 1e-5
}

/// The face of `solid` nearest to `pt`.
pub fn nearest_face(solid: &Shape, pt: Pnt) -> Result<Face, Refusal> {
    let mut best: Option<(f64, Face)> = None;
    for f in all_faces(solid) {
        let mut d = f64::INFINITY;
        if let (Some(surf), loc) = bt::surface(&f) {
            let pt_local = match loc.transformation().inverted() {
                Ok(inv) => pt.transformed(&inv),
                Err(_) => pt,
            };
            let (u1, u2, v1, v2) = occt_shapeanalysis::shape_analysis::get_face_uv_bounds(&f);
            let mut sas = occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface::new(surf.clone());
            if u1.is_finite() && u2.is_finite() && v1.is_finite() && v2.is_finite() {
                sas.set_domain(u1, u2, v1, v2);
            }
            let uv = sas.value_of_uv(pt_local, 1e-6);
            let mut fc = occt_classify::brep_class::FaceClassifier::new();
            if fc.perform(&f, &uv, 1e-4, false, 0.1).is_ok()
                && matches!(fc.state(), occt_topo::State::In | occt_topo::State::On)
            {
                d = d.min(sas.value(uv.x(), uv.y()).distance(&pt_local));
            }
            if u1.is_finite() && u2.is_finite() && v1.is_finite() && v2.is_finite() {
                let n = 12usize;
                for i in 0..=n {
                    let u = u1 + (u2 - u1) * (i as f64) / (n as f64);
                    for j in 0..=n {
                        let v = v1 + (v2 - v1) * (j as f64) / (n as f64);
                        if let Ok(q) = surf.d0(u, v) {
                            let dq = q.distance(&pt_local);
                            if dq < d
                                && fc.perform(&f, &Pnt2d::new(u, v), 1e-4, false, 1e-4).is_ok()
                                && matches!(fc.state(), occt_topo::State::In | occt_topo::State::On)
                            {
                                d = dq;
                            }
                        }
                    }
                }
            }
        }
        for e in all_edges(f.as_shape()) {
            if let Ok((Some(c), t0, t1)) = bt::curve_transformed(&e) {
                for k in 0..=4 {
                    let t = t0 + (t1 - t0) * (k as f64) / 4.0;
                    if let Ok(q) = c.value(t) {
                        d = d.min(q.distance(&pt));
                    }
                }
            }
        }
        if best.as_ref().is_none_or(|b| d < b.0) {
            best = Some((d, f));
        }
    }
    best.map(|(_, f)| f)
        .ok_or_else(|| Refusal("solid has no faces".into()))
}

pub fn param_f64(key: &str, default: f64) -> f64 {
    let Ok(raw) = std::env::var("BREP_BENCH_PARAMS") else {
        return default;
    };
    let needle = format!("\"{key}\"");
    let mut rest = raw.as_str();
    while let Some(pos) = rest.find(&needle) {
        let after = rest[pos + needle.len()..].trim_start();
        if let Some(after_colon) = after.strip_prefix(':') {
            let val_str = after_colon.trim_start();
            let end = val_str
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
                .unwrap_or(val_str.len());
            if let Ok(v) = val_str[..end].parse::<f64>() {
                return v;
            }
        }
        rest = &rest[pos + needle.len()..];
    }
    default
}

pub enum MeridianSeg {
    Line((f64, f64), (f64, f64)),
    Arc {
        center: (f64, f64),
        radius: f64,
        start: (f64, f64),
        end: (f64, f64),
        ccw: bool,
    },
}

pub fn revolve_meridian(segs: &[MeridianSeg], angle: f64) -> Result<Shape, Refusal> {
    let mut edges: Vec<Edge> = Vec::with_capacity(segs.len());
    let dir_neg_y = Dir::new(0.0, -1.0, 0.0)?;
    let dir_pos_y = Dir::new(0.0, 1.0, 0.0)?;
    for seg in segs {
        match *seg {
            MeridianSeg::Line((r0, z0), (r1, z1)) => {
                let me = MakeEdge::from_points(&Pnt::new(r0, 0.0, z0), &Pnt::new(r1, 0.0, z1))?;
                edges.push(me.edge()?.clone());
            }
            MeridianSeg::Arc {
                center: (rc, zc),
                radius,
                start: (r0, z0),
                end: (r1, z1),
                ccw,
            } => {
                let (ax, t0, mut t1) = if ccw {
                    let ax = Ax2::new(Pnt::new(rc, 0.0, zc), dir_neg_y, Dir::DX)?;
                    let a0 = (z0 - zc).atan2(r0 - rc).rem_euclid(std::f64::consts::TAU);
                    let a1 = (z1 - zc).atan2(r1 - rc).rem_euclid(std::f64::consts::TAU);
                    (ax, a0, a1)
                } else {
                    let ax = Ax2::new(Pnt::new(rc, 0.0, zc), dir_pos_y, Dir::DX)?;
                    let a0 = (-(z0 - zc)).atan2(r0 - rc).rem_euclid(std::f64::consts::TAU);
                    let a1 = (-(z1 - zc)).atan2(r1 - rc).rem_euclid(std::f64::consts::TAU);
                    (ax, a0, a1)
                };
                if t1 <= t0 + 1e-12 {
                    t1 += std::f64::consts::TAU;
                }
                let circ = Arc::new(Curve::Circle(Circle::new(ax, radius)?));
                let me = MakeEdge::curve_params(&circ, t0, t1)?;
                edges.push(me.edge()?.clone());
            }
        }
    }
    let mw = MakeWire::from_edges(&edges)?;
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, 0.0),
        dir_neg_y,
        Dir::DX,
    )?)));
    let mf = MakeFace::surface_wire(&pl, mw.wire()?, true)?;
    let s = revolve(
        mf.face_result()?.as_shape(),
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ),
        angle,
    )?;
    if occt_gprop::volume_properties(&s, false, false)
        .map(|vp| vp.mass() < 0.0)
        .unwrap_or(false)
    {
        Ok(s.reversed())
    } else {
        Ok(s)
    }
}

/// Box from `lo` to `hi` with its four vertical edges rounded to `radius`.
pub fn rounded_box_z(lo: Pnt, hi: Pnt, radius: f64) -> Result<Shape, Refusal> {
    let bx = box_corners(lo, hi)?;
    let z_mid = 0.5 * (lo.z() + hi.z());
    let vert = edges_where(&bx, |m| (m.z() - z_mid).abs() < 1e-5);
    fillet_edges(&bx, &vert, radius)
}

/// The side faces of a box (or pocket) spanning `lo..hi`, plus its four vertical corner rounds if `radius > 0`.
pub fn box_sides(
    solid: &Shape,
    lo: (f64, f64, f64),
    hi: (f64, f64, f64),
    radius: f64,
) -> Result<Vec<Face>, Refusal> {
    let (x0, y0, z0) = lo;
    let (x1, y1, z1) = hi;
    let xm = 0.5 * (x0 + x1);
    let ym = 0.5 * (y0 + y1);
    let zm = 0.5 * (z0 + z1);
    let mut pts = vec![
        Pnt::new(x0, ym, zm),
        Pnt::new(x1, ym, zm),
        Pnt::new(xm, y0, zm),
        Pnt::new(xm, y1, zm),
    ];
    if radius > 0.0 {
        let k = radius * (1.0 - 0.5_f64.sqrt());
        pts.push(Pnt::new(x0 + k, y0 + k, zm));
        pts.push(Pnt::new(x1 - k, y0 + k, zm));
        pts.push(Pnt::new(x1 - k, y1 - k, zm));
        pts.push(Pnt::new(x0 + k, y1 - k, zm));
    }
    pts.into_iter().map(|p| face_through(solid, p)).collect()
}

/// The faces given, as one shape (a compound), for a feature's From or Until.
pub fn faces_compound(faces: &[Face]) -> Result<Shape, Refusal> {
    let b = occt_topo::Builder;
    let c = b.make_compound();
    for f in faces {
        b.add(c.as_shape(), f.as_shape())?;
    }
    Ok(c.into_shape())
}

/// What the prism feature gave, or why it gave nothing.
fn feature_result(mp: &occt_feat::MakePrism) -> Result<Shape, Refusal> {
    if mp.is_done() {
        Ok(mp.shape().clone())
    } else {
        Err(Refusal(format!(
            "prism feature not done ({:?} / {:?})",
            mp.current_status_error(),
            mp.prism_status()
        )))
    }
}

/// BRepFeat_MakePrism: `profile` (on `sketch`, a face of `base`, if any) extruded along `dir` up to `until`, fused
/// with `base` (`fuse`) or cut from it.
pub fn prism_up_to(
    base: &Shape,
    profile: &Face,
    sketch: Option<&Face>,
    dir: Dir,
    fuse: bool,
    until: &Shape,
) -> Result<Shape, Refusal> {
    let mut mp = occt_feat::MakePrism::new(base, profile.as_shape(), sketch, &dir, fuse as i32, false);
    mp.perform_until(until)?;
    feature_result(&mp)
}

/// BRepFeat_MakeRevol: `profile` (on `sketch`, a face of `base`, if any) turned about `axis` until it meets
/// `until`, fused with `base` (`fuse`) or cut from it.
pub fn revol_up_to(
    base: &Shape,
    profile: &Face,
    sketch: Option<&Face>,
    axis: Ax1,
    fuse: bool,
    until: &Shape,
) -> Result<Shape, Refusal> {
    let mut mr = occt_feat::MakeRevol::new(base, profile.as_shape(), sketch, &axis, fuse as i32, false);
    mr.perform_until(until)?;
    if mr.is_done() {
        Ok(mr.shape().clone())
    } else {
        Err(Refusal(format!(
            "revolved feature not done ({:?} / {:?})",
            mr.current_status_error(),
            mr.revol_status()
        )))
    }
}

/// BRepFeat_MakePrism: `profile` extruded along `dir` from `from` up to `until`, fused with `base` (`fuse`) or cut
/// from it.
pub fn prism_from_to(
    base: &Shape,
    profile: &Face,
    sketch: Option<&Face>,
    dir: Dir,
    fuse: bool,
    from: &Shape,
    until: &Shape,
) -> Result<Shape, Refusal> {
    let mut mp = occt_feat::MakePrism::new(base, profile.as_shape(), sketch, &dir, fuse as i32, false);
    mp.perform_from_until(from, until)?;
    feature_result(&mp)
}

/// The solid hollowed to a wall `thickness` thick with no opening: the solid less its inner parallel body,
/// one solid bounded by the outside and a closed cavity facing in.
pub fn hollow_closed(solid: &Shape, thickness: f64) -> Result<Shape, Refusal> {
    let mut maker = MakeThickSolid::new();
    maker.make_closed_hollow_by_join(solid, -thickness, 1e-7, true, false, JoinType::Arc);
    if !maker.is_done() {
        return Err("MakeThickSolid declined the closed hollow".into());
    }
    Ok(maker.shape().clone())
}

/// The solid spheroid (x^2 + y^2)/equator^2 + z^2/pole^2 <= 1, turned about z from a half ellipse.
pub fn spheroid(equator: f64, pole: f64) -> Result<Shape, Refusal> {
    use occt_geom::{Curve, Ellipse, Plane, Surface};
    use occt_gp::{Ax2, Ax3, Dir};
    use std::f64::consts::{FRAC_PI_2, PI, TAU};
    use std::sync::Arc;
    let o = Pnt::new(0.0, 0.0, 0.0);
    // The half on x >= 0: the major axis along z (prolate) or x (oblate).
    let (frame, major, minor, a, b) = if pole >= equator {
        (Ax2::new(o, Dir::DY, Dir::DZ)?, pole, equator, 0.0, PI)
    } else {
        (Ax2::new(o, Dir::new(0.0, -1.0, 0.0)?, Dir::DX)?, equator, pole, -FRAC_PI_2, FRAC_PI_2)
    };
    let el = Arc::new(Curve::Ellipse(Ellipse::new(frame, major, minor)?));
    let arc = MakeEdge::curve_params(&el, a, b)?.edge()?.clone();
    let (p0, p1) = (occt_geom::GeomCurve::value(el.as_ref(), a)?, occt_geom::GeomCurve::value(el.as_ref(), b)?);
    let axis = MakeEdge::from_points(&p1, &p0)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[arc, axis])?.wire()?.clone();
    let xz = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&Ax2::new(o, Dir::DY, Dir::DZ)?))));
    let face = MakeFace::surface_wire(&xz, &wire, true)?.face_result()?.clone();
    crate::sweep::outward(&revolve(face.as_shape(), occt_gp::gp::OZ, TAU)?)
}

/// The sheet thickened by `below` against its normals and `above` along them (the kernel's simple
/// thickening: faces moved by offset surfaces, walls ruled between the rims).
pub fn thicken_both_sides(sheet: &Shape, below: f64, above: f64) -> Result<Shape, Refusal> {
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_simple_both_sides(sheet, below, above);
    if !maker.is_done() {
        return Err("MakeThickSolid declined to thicken the sheet".into());
    }
    Ok(maker.shape().clone())
}

/// The sheet of flat faces swept by the polyline `pts` (open) pushed along `v`: one face per segment,
/// sharing the edges swept by the inner points.
pub fn creased_sheet(pts: &[Pnt], v: Vec3) -> Result<Shape, Refusal> {
    let mut edges = Vec::with_capacity(pts.len().saturating_sub(1));
    for w in pts.windows(2) {
        edges.push(MakeEdge::from_points(&w[0], &w[1])?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    extrude(wire.as_shape(), v)
}

/// The normal of the sheet's flat face whose plane holds `p`, as the face is oriented (so the side
/// a positive thickening moves it to).
pub fn flat_face_normal_at(sheet: &Shape, p: Pnt) -> Result<Dir, Refusal> {
    let mut ex = occt_topo::Explorer::find(sheet, ShapeEnum::Face);
    while ex.more() {
        let f = Face::from_shape_unchecked(ex.current().clone());
        ex.next();
        let (Some(hs), loc) = bt::surface(&f) else {
            continue;
        };
        let Surface::Plane(pl) = hs.as_ref() else {
            continue;
        };
        let pln = Pln::new(*pl.position()).transformed(loc.transformation());
        if pln.distance(&p) > 1e-9 {
            continue;
        }
        // The surface's normal, D1u x D1v: against the axis on a left-handed frame (MakeRevol makes
        // one for a face swept from a line square to the axis, as OCCT's BRepSweep does).
        let n = if pl.position().direct() { *pln.axis().direction() } else { pln.axis().direction().reversed() };
        return Ok(if f.orientation() == occt_topo::Orientation::Reversed {
            n.reversed()
        } else {
            n
        });
    }
    Err("no flat face of the sheet holds the point".into())
}

/// A sheet thickened by `distance` along its normals (against them when negative) by MakeOffset's
/// thickening (`BRepOffset_MakeOffset`, arc join): its faces moved, tubes rolled along the creases the
/// move opens, the moved faces cut where they cross (all pairs of them when cutting only neighbours leaves
/// no solid, as past a bend's radius), walls built between the sheet's free boundary and its moved copy.
pub fn thicken_by_arc(sheet: &Shape, distance: f64) -> Result<Shape, Refusal> {
    thicken_joined(sheet, distance, JoinType::Arc)
}

/// A cup turned a whole turn about the z axis: a flat floor, the disk of radius `floor` in z = 0; a bend,
/// the quarter torus of tube radius `bend` from the floor's edge out and up to the circle of radius
/// `floor + bend` at z = `bend`; a wall, the cylinder of that radius up to z = `top`.
pub fn cup_sheet(floor: f64, bend: f64, top: f64) -> Result<Shape, Refusal> {
    let ny = Dir::new(0.0, -1.0, 0.0)?;
    let circle = Circle::new(Ax2::new(Pnt::new(floor, 0.0, bend), ny, Dir::DX)?, bend)?;
    let edges = [
        MakeEdge::from_points(&Pnt::new(0.0, 0.0, 0.0), &Pnt::new(floor, 0.0, 0.0))?.edge()?.clone(),
        MakeEdge::curve_params(&Arc::new(Curve::Circle(circle)), 1.5 * std::f64::consts::PI, std::f64::consts::TAU)?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(floor + bend, 0.0, bend), &Pnt::new(floor + bend, 0.0, top))?.edge()?.clone(),
    ];
    let profile = MakeWire::from_edges(&edges)?.wire()?.clone();
    let oz = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ);
    Ok(MakeRevol::full(profile.as_shape(), &oz, true)?.shape().clone())
}

/// A cup thickened by `thickness` to its inside (up from the floor, in from the wall) by MakeOffset's
/// thickening with the arc join.
pub fn cup_thickened_inside(floor: f64, bend: f64, top: f64, thickness: f64) -> Result<Shape, Refusal> {
    let sheet = cup_sheet(floor, bend, top)?;
    let n = flat_face_normal_at(&sheet, Pnt::new(0.5 * floor, 0.0, 0.0))?;
    thicken_by_arc(&sheet, if n.z() > 0.0 { thickness } else { -thickness })
}

/// A sheet thickened by `distance` with MakeOffset's thickening and the given join at its creases.
pub fn thicken_joined(sheet: &Shape, distance: f64, join: JoinType) -> Result<Shape, Refusal> {
    let mut mk = MakeOffset::new();
    mk.initialize(sheet, distance, 1e-7, OffsetMode::Skin, false, false, join, true, false);
    mk.make_offset_shape();
    if !mk.is_done() {
        return Err(Refusal(format!("MakeOffset did not thicken the sheet: {:?}", mk.error())));
    }
    positive_solid(mk.shape().clone())
}

/// A solid offset by `distance` by the general offset engine (`BRepOffset_MakeOffset`, arc join) in its
/// complete intersection mode: every pair of moved faces is cut, so faces whose offset turns inside out
/// (a fillet or round of a radius below the distance) drop out and their neighbours meet.
pub fn offset_complete_by_arc(solid: &Shape, distance: f64) -> Result<Shape, Refusal> {
    // a boolean's result is a compound holding the solid: MakeOffset closes its result into a solid
    // only when it is given a solid
    let solids = occt_topo::Explorer::find(solid, ShapeEnum::Solid);
    let solid = if solid.shape_type() == ShapeEnum::Compound && solids.more() {
        let one = solids.current().clone();
        let mut rest = occt_topo::Explorer::find(solid, ShapeEnum::Solid);
        rest.next();
        if rest.more() {
            return Err("the offset engine takes one solid".into());
        }
        one
    } else {
        solid.clone()
    };
    let solid = &solid;
    let mut eng = occt_offset::engine::OffsetEngine::new(
        solid,
        distance,
        1e-7,
        true,
        occt_offset::JoinType::Arc,
        false,
    );
    let out = eng.perform()?;
    positive_solid(out)
}

fn positive_solid(s: Shape) -> Result<Shape, Refusal> {
    if s.shape_type() != occt_topo::ShapeEnum::Solid {
        return Err(format!("the offset engine gave a {:?}, not a solid", s.shape_type()).into());
    }
    match occt_gprop::volume_properties(&s, false, false) {
        Ok(vp) if vp.mass() < 0.0 => Ok(s.reversed()),
        _ => Ok(s),
    }
}

/// A sheet thickened by `distance` along its normals (against them when negative) with the kernel's simple
/// thickening: its faces moved by their offset surfaces, walls ruled between the boundaries. Only a sheet
/// whose faces meet tangent (no crease to join) and whose offsets keep their shape.
pub fn thicken(sheet: &Shape, distance: f64) -> Result<Shape, Refusal> {
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_simple(sheet, distance);
    if !maker.is_done() {
        return Err(format!("MakeThickSolid declined to thicken the sheet by {distance}").into());
    }
    let solid = maker.shape().clone();
    match occt_gprop::volume_properties(&solid, false, false) {
        Ok(vp) if vp.mass() < 0.0 => Ok(solid.reversed()),
        _ => Ok(solid),
    }
}

/// The circle edge of `solid` of radius `r` at height `z` about the z axis, and the face along it
/// that is not a ball's.
fn rim_and_face(solid: &Shape, r: f64, z: f64) -> Result<(Edge, Face), Refusal> {
    let scale = r.abs().max(z.abs()).max(1.0);
    let rim = all_edges(solid)
        .into_iter()
        .filter(|e| !bt::degenerated(e))
        .find(|e| {
            edge_midpoint(e).is_some_and(|q| {
                (q.z() - z).abs() <= 1e-9 * scale && (q.x().hypot(q.y()) - r).abs() <= 1e-9 * scale
            })
        })
        .ok_or("no rim at the given circle")?;
    let face = all_faces(solid)
        .into_iter()
        .filter(|f| {
            all_edges(f.as_shape())
                .iter()
                .any(|e| e.as_shape().is_same(rim.as_shape()))
        })
        .find(|f| !matches!(bt::surface(f).0.as_deref(), Some(Surface::Sphere(_))))
        .ok_or("the rim has no face but the ball's")?;
    Ok((rim, face))
}

fn chamfered(chamfer: &mut MakeChamfer) -> Result<Shape, Refusal> {
    chamfer.build();
    if !chamfer.is_done() {
        return Err(format!("MakeChamfer could not chamfer the rim: {:?}", chamfer.last_error()).into());
    }
    Ok(chamfer.shape()?.clone())
}

/// `solid` (a solid of revolution about the z axis) with its rim, the circle of radius `r` at
/// height `z`, chamfered by MakeChamfer's distance-angle chamfer: `distance` along the rim's
/// face that is not the ball's, the chamfer making `angle_deg` with that face.
pub fn rim_chamfer_da(
    solid: &Shape,
    r: f64,
    z: f64,
    distance: f64,
    angle_deg: f64,
) -> Result<Shape, Refusal> {
    let (rim, reference) = rim_and_face(solid, r, z)?;
    let mut chamfer = MakeChamfer::new(solid.clone());
    chamfer.add_da(distance, angle_deg.to_radians(), &rim, &reference);
    chamfered(&mut chamfer)
}

/// `solid` (a solid of revolution about the z axis) with its rim, the circle of radius `r` at
/// height `z`, chamfered by two distances: `on_face` along the rim's face that is not the ball's,
/// `on_ball` along the ball.
pub fn rim_chamfer_two_dist(
    solid: &Shape,
    r: f64,
    z: f64,
    on_face: f64,
    on_ball: f64,
) -> Result<Shape, Refusal> {
    let (rim, reference) = rim_and_face(solid, r, z)?;
    let mut chamfer = MakeChamfer::new(solid.clone());
    chamfer.add_two_dist(on_face, on_ball, &rim, &reference);
    chamfered(&mut chamfer)
}

/// The solid of revolution about the z axis of the meridian through `points` (ρ, z), in order and
/// closed; `arcs` names the segments (by the index of their first point) that are arcs of a circle
/// about the origin of the meridian plane's z axis, centred at `(0, zc)` as given.
pub fn revolved_meridian(points: &[(f64, f64)], arcs: &[(usize, f64)]) -> Result<Shape, Refusal> {
    let n = points.len();
    let mut segs = Vec::with_capacity(n);
    for k in 0..n {
        let (a, b) = (points[k], points[(k + 1) % n]);
        if let Some(&(_, zc)) = arcs.iter().find(|&&(i, _)| i == k) {
            let radius = a.0.hypot(a.1 - zc);
            let ccw = a.0 * (b.1 - zc) - (a.1 - zc) * b.0 > 0.0;
            segs.push(MeridianSeg::Arc { center: (0.0, zc), radius, start: a, end: b, ccw });
        } else {
            segs.push(MeridianSeg::Line(a, b));
        }
    }
    revolve_meridian(&segs, std::f64::consts::TAU)
}

/// The solid lofted through its end sections along the cubic Bézier `guide` and its three mirror images in the
/// xz and yz planes (y, x, or both negated): the kernel's loft along guides. Each end is the polygon through the
/// four guides' end points, or the point where they all meet.
pub fn loft_on_four_mirrored_guides(guide: &[[f64; 3]]) -> Result<Shape, Refusal> {
    use occt_brepfill::api::LoftWithGuides;
    // counter-clockwise seen from +z
    let signs = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
    let mirrored = |sx: f64, sy: f64| -> Vec<Pnt> {
        guide.iter().map(|&[x, y, z]| Pnt::new(sx * x, sy * y, z)).collect()
    };
    let mut loft = LoftWithGuides::new(true);
    for end in [0, guide.len() - 1] {
        let corners: Vec<Pnt> = signs.iter().map(|&(sx, sy)| mirrored(sx, sy)[end]).collect();
        if corners.iter().all(|p| p.distance(&corners[0]) < 1e-9) {
            loft.add_vertex(&occt_brepbuilder::MakeVertex::new(&corners[0]));
        } else {
            loft.add_wire(&polygon_wire(&corners)?);
        }
    }
    for &(sx, sy) in &signs {
        let curve = Arc::new(Curve::Bezier(BezierCurve::new(mirrored(sx, sy))?));
        loft.add_guide(occt_brepbuilder::MakeEdge::curve(&curve)?.edge()?.as_shape());
    }
    loft.build()?;
    Ok(loft.shape()?.clone())
}
