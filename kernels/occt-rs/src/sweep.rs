//! Shared helpers for the `swept/` brep-bench cases — pure-Rust port of `kernels/occt/sweep.py`.
//!
//! Builds the solid a moving tool passes through from what its leading faces sweep under
//! translations (`slid`), rotations (`turned`), and helical / variable-lead threads (`threaded`,
//! `screwed`), splitting faces along their contact curves with `SplitterApi`.

use crate::helpers::{cut as bop_cut, extrude, polygon_face, revolve, rotate, translate};
use crate::Refusal;
use occt_bop::{Fuse, SplitterApi};
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::{build_curve3d, orient_closed_solid};
use occt_brepbuilder2::modifier::Transform;
use occt_brepbuilder2::reshape::ReShape;
use occt_brepfill::api::MakePipeShell;
use occt_classify::brep_class::FaceClassifier;
use occt_geom::geom2d::{BezierCurve2d, Curve2d, HCurve2d};
use occt_geom::{CylindricalSurface, HSurface, Plane, Shape as Continuity, Surface};
use occt_gp::{gp, Ax1, Ax3, Dir, Pnt, Pnt2d, Trsf, Vec3, D};
use occt_gprop::face::GFace;
use occt_gprop::volume_properties;
use occt_sewing::Sewing;
use occt_shapeanalysis::shape_analysis::{outer_wire, FreeBounds};
use occt_shapeupgrade::UnifySameDomain;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::{self, Explorer};
use occt_topo::{
    Builder as TopoBuilder, Edge, Face, IndexedMapOfShape, Shape, ShapeEnum, Shell, State, Vertex,
    Wire,
};
use std::f64::consts::PI;
use std::sync::Arc;

pub const REACH: f64 = 100.0;
pub const SQUARE: f64 = 1e-9;
pub const SAMPLES: usize = 9;
pub const SPAN: f64 = 180.0;

/// Either a global splitting face (cuts every face of the tool it crosses) or a `(face, cutter)`
/// pair that splits only that face.
#[derive(Clone)]
pub enum SplitCut {
    Global(Shape),
    Single(Face, Shape),
}

impl From<Shape> for SplitCut {
    fn from(s: Shape) -> Self {
        SplitCut::Global(s)
    }
}

impl From<Face> for SplitCut {
    fn from(f: Face) -> Self {
        SplitCut::Global(f.into_shape())
    }
}

pub fn found(shape: &Shape, kind: ShapeEnum) -> Vec<Shape> {
    let mut map = IndexedMapOfShape::new();
    top_exp::map_shapes(shape, kind, &mut map);
    (1..=map.extent())
        .map(|i| map.find_key(i).clone())
        .collect()
}

pub fn found_faces(shape: &Shape) -> Vec<Face> {
    found(shape, ShapeEnum::Face)
        .into_iter()
        .map(Face::from_shape_unchecked)
        .collect()
}

pub fn compound(shapes: &[Shape]) -> Shape {
    let comp = TopoBuilder.make_compound();
    for s in shapes {
        let _ = TopoBuilder.add(comp.as_shape(), s);
    }
    comp.into_shape()
}

/// A square face of the plane through `point` perpendicular to `normal`, reaching `reach` either way.
pub fn plane(point: (f64, f64, f64), normal: (f64, f64, f64)) -> Result<Shape, Refusal> {
    plane_reach(point, normal, REACH)
}

pub fn plane_reach(
    point: (f64, f64, f64),
    normal: (f64, f64, f64),
    reach: f64,
) -> Result<Shape, Refusal> {
    let dir = Dir::new(normal.0, normal.1, normal.2)?;
    let pl: HSurface = Arc::new(Surface::Plane(Plane::from_pnt_dir(
        Pnt::new(point.0, point.1, point.2),
        dir,
    )));
    let mf = MakeFace::surface_bounds(&pl, -reach, reach, -reach, reach, 1e-7)?;
    Ok(mf.face_result()?.clone().into_shape())
}

pub fn moved(shape: &Shape, trsf: &Trsf) -> Result<Shape, Refusal> {
    let tr = Transform::new(shape, trsf, true)?;
    Ok(tr.shape()?.clone())
}

pub fn shift(shape: &Shape, v: (f64, f64, f64)) -> Result<Shape, Refusal> {
    translate(shape, v.0, v.1, v.2)
}

pub fn turn(shape: &Shape, axis: Ax1, degrees: f64) -> Result<Shape, Refusal> {
    rotate(shape, axis, degrees.to_radians())
}

pub fn screw(shape: &Shape, lead: f64, degrees: f64) -> Result<Shape, Refusal> {
    let mut rot = Trsf::new();
    rot.set_rotation(&gp::OZ, degrees.to_radians());
    let mut rise = Trsf::new();
    rise.set_translation(&Vec3::new(0.0, 0.0, lead * degrees / 360.0));
    let trsf = rise.multiplied(&rot);
    moved(shape, &trsf)
}

pub fn split_shell(tool: &Shape, cuts: &[Shape]) -> Result<Shape, Refusal> {
    let shells = found(tool, ShapeEnum::Shell);
    if shells.is_empty() {
        return Err("tool has no shell to split".into());
    }
    let mut sp = SplitterApi::new();
    sp.set_arguments(shells);
    sp.set_tools(cuts.to_vec());
    sp.build();
    if !sp.is_done() {
        return Err("SplitterApi could not split the tool along its contact".into());
    }
    Ok(sp.shape().clone())
}

pub fn split_solid(tool: &Shape, cuts: &[Shape]) -> Result<Shape, Refusal> {
    let split = split_shell(tool, cuts)?;
    let shells = found(&split, ShapeEnum::Shell);
    if shells.len() != 1 {
        return Err("the tool's split faces did not close into a single shell".into());
    }
    let sh = Shell::from_shape_unchecked(shells[0].clone());
    let ms = MakeSolid::from_shells(&[sh])?;
    Ok(ms.solid().clone().into_shape())
}

pub fn split(tool: &Shape, cuts: &[SplitCut]) -> Result<Vec<Face>, Refusal> {
    split_mode(tool, cuts, false)
}

fn split_mode(tool: &Shape, cuts: &[SplitCut], preserve_shared: bool) -> Result<Vec<Face>, Refusal> {
    let mut singles: Vec<(Face, Shape)> = Vec::new();
    let mut globals: Vec<Shape> = Vec::new();
    for c in cuts {
        match c {
            SplitCut::Global(s) => globals.push(s.clone()),
            SplitCut::Single(f, s) => singles.push((f.clone(), s.clone())),
        }
    }

    if preserve_shared && !singles.is_empty() {
        // Keep shared edges between faces (needed by FreeBounds::from_shape_shared in `whole=true`
        // piped sweeps): filter `singles` to cutters that actually split their targeted face, then
        // split the whole shell together via `split_shell`.
        for (tf, cutter) in singles {
            let mut sp = SplitterApi::new();
            sp.set_arguments(vec![tf.into_shape()]);
            sp.set_tools(vec![cutter.clone()]);
            sp.build();
            if sp.is_done() && found_faces(sp.shape()).len() > 1 {
                globals.push(cutter);
            }
        }
        return if globals.is_empty() {
            Ok(found_faces(tool))
        } else {
            let sp = split_shell(tool, &globals)?;
            Ok(found_faces(&sp))
        };
    }

    let mut cur_faces = if globals.is_empty() {
        found_faces(tool)
    } else {
        let sp = split_shell(tool, &globals)?;
        found_faces(&sp)
    };

    if !singles.is_empty() {
        // Split each targeted face individually with its own cutter using SplitterApi on that face.
        let mut out = Vec::with_capacity(cur_faces.len() + singles.len());
        for f in cur_faces {
            let matching_cutters: Vec<Shape> = singles
                .iter()
                .filter(|(tf, _)| tf.as_shape().is_same(f.as_shape()))
                .map(|(_, c)| c.clone())
                .collect();
            if matching_cutters.is_empty() {
                out.push(f);
            } else {
                let mut sp = SplitterApi::new();
                sp.set_arguments(vec![f.clone().into_shape()]);
                sp.set_tools(matching_cutters);
                sp.build();
                if !sp.is_done() {
                    return Err("SplitterApi could not split a single face along its contact".into());
                }
                let pieces = found_faces(sp.shape());
                if pieces.is_empty() {
                    out.push(f);
                } else {
                    out.extend(pieces);
                }
            }
        }
        cur_faces = out;
    }

    Ok(cur_faces)
}

/// +1 if `face` leads the motion all over, -1 if it trails all over, 0 if motion runs along it.
/// Returns `Err` if the face both leads and trails (missed contact split).
pub fn leads<F>(face: &Face, velocity: &F) -> Result<i32, Refusal>
where
    F: Fn(Pnt) -> Vec3,
{
    let gface = GFace::with_face(face, false)?;
    let (u0, u1, v0, v1) = gface.bounds();
    let mut has_pos = false;
    let mut has_neg = false;
    let mut clf = FaceClassifier::new();

    for i in 0..SAMPLES {
        for j in 0..SAMPLES {
            let u = u0 + (u1 - u0) * (i as f64 + 0.5) / SAMPLES as f64;
            let v = v0 + (v1 - v0) * (j as f64 + 0.5) / SAMPLES as f64;
            if clf.perform(face, &Pnt2d::new(u, v), 1e-9, false, 0.0).is_err() {
                continue;
            }
            if clf.state() != State::In {
                continue;
            }
            let Ok((p, n)) = gface.normal(u, v) else {
                continue;
            };
            let w = velocity(p);
            let nm = n.magnitude();
            let wm = w.magnitude();
            if nm <= 1e-15 || wm <= 1e-15 {
                continue;
            }
            let c = n.dot(&w) / (nm * wm);
            if c.abs() >= SQUARE {
                if c > 0.0 {
                    has_pos = true;
                } else {
                    has_neg = true;
                }
            }
        }
    }
    if has_pos && has_neg {
        return Err("a face is split short of its contact: it both leads and trails".into());
    }
    Ok(if has_pos {
        1
    } else if has_neg {
        -1
    } else {
        0
    })
}

pub fn leading<F>(tool: &Shape, cuts: &[SplitCut], velocity: F) -> Result<Vec<Face>, Refusal>
where
    F: Fn(Pnt) -> Vec3,
{
    leading_mode(tool, cuts, velocity, false)
}

fn leading_mode<F>(
    tool: &Shape,
    cuts: &[SplitCut],
    velocity: F,
    preserve_shared: bool,
) -> Result<Vec<Face>, Refusal>
where
    F: Fn(Pnt) -> Vec3,
{
    let faces = split_mode(tool, cuts, preserve_shared)?;
    let mut out = Vec::new();
    for f in faces {
        if leads(&f, &velocity)? > 0 {
            out.push(f);
        }
    }
    Ok(out)
}

pub fn outward(solid: &Shape) -> Result<Shape, Refusal> {
    let vp = volume_properties(solid, false, false)?;
    if vp.mass() < 0.0 {
        Ok(solid.reversed())
    } else {
        Ok(solid.clone())
    }
}

pub fn flattened(solid: &Shape, axis: Ax1) -> Result<Shape, Refusal> {
    let d = *axis.direction();
    let dv = Vec3::from_dir(&d);
    let orig = *axis.location();
    let mut reshape = ReShape::new();
    let mut changed = false;

    for face in found_faces(solid) {
        let (Some(surf), _loc) = bt::surface(&face) else {
            continue;
        };
        if !matches!(*surf, Surface::Revolution(_)) {
            continue;
        }
        let gface = match GFace::with_face(&face, false) {
            Ok(g) => g,
            Err(_) => continue,
        };
        let (u0, u1, v0, v1) = gface.bounds();
        let Ok((p, n)) = gface.normal(0.5 * (u0 + u1), 0.5 * (v0 + v1)) else {
            continue;
        };
        let nm = n.magnitude();
        if nm <= 1e-15 {
            continue;
        }
        let n_unit = n.multiplied(1.0 / nm);
        if n_unit.crossed(&dv).magnitude() > 1e-9 {
            continue;
        }
        let level = Vec3::from_points(&orig, &p).dot(&dv);
        let mut flat_ok = true;
        let mut ex_v = Explorer::find(face.as_shape(), ShapeEnum::Vertex);
        while ex_v.more() {
            let v = Vertex::from_shape_unchecked(ex_v.current().clone());
            let vp = bt::pnt(&v);
            let h = Vec3::from_points(&orig, &vp).dot(&dv);
            if (h - level).abs() > 1e-9 {
                flat_ok = false;
                break;
            }
            ex_v.next();
        }
        if !flat_ok {
            continue;
        }

        let normal = if n.dot(&dv) > 0.0 { d } else { d.reversed() };
        let pl: HSurface = Arc::new(Surface::Plane(Plane::from_pnt_dir(p, normal)));
        let outer = outer_wire(&face);
        let mut mf = MakeFace::surface_wire(&pl, &outer, true)?;
        for ws in found(face.as_shape(), ShapeEnum::Wire) {
            if !ws.is_same(outer.as_shape()) {
                mf.add(&Wire::from_shape_unchecked(ws))?;
            }
        }
        let flat = mf.face_result()?.clone();
        reshape.replace(face.as_shape(), flat.as_shape());
        changed = true;
    }

    if changed {
        Ok(reshape.apply(solid, ShapeEnum::Shape)?)
    } else {
        Ok(solid.clone())
    }
}

pub fn slid(tool: &Shape, vector: (f64, f64, f64), cuts: &[SplitCut]) -> Result<Vec<Shape>, Refusal> {
    let slide = Vec3::new(vector.0, vector.1, vector.2);
    let faces = leading(tool, cuts, |_| slide)?;
    let mut res = Vec::with_capacity(1 + faces.len());
    res.push(tool.clone());
    for face in faces {
        res.push(extrude(face.as_shape(), slide)?);
    }
    Ok(res)
}

pub fn turned(
    tool: &Shape,
    axis: Ax1,
    degrees: f64,
    cuts: &[SplitCut],
    span: f64,
) -> Result<Vec<Shape>, Refusal> {
    let orig = *axis.location();
    let dvec = Vec3::from_dir(axis.direction());
    let faces = leading(tool, cuts, move |p| dvec.crossed(&Vec3::from_points(&orig, &p)))?;
    let spans = ((degrees.abs() / span) - 1e-9).ceil().max(1.0) as usize;
    let step = degrees / spans as f64;
    let mut swept = Vec::with_capacity(1 + spans * faces.len());
    swept.push(tool.clone());
    for k in 0..spans {
        for face in &faces {
            let moved_face = turn(face.as_shape(), axis, k as f64 * step)?;
            let rev = revolve(&moved_face, axis, step.to_radians())?;
            let flat = flattened(&rev, axis)?;
            swept.push(outward(&flat)?);
        }
    }
    Ok(swept)
}

pub fn risen(lead: f64, growth: f64, degrees: f64) -> f64 {
    let s = degrees / 360.0;
    lead * s + growth * s * s
}

pub fn threaded_motion(lead: f64, growth: f64, start: f64, degrees: f64) -> Trsf {
    let mut rot = Trsf::new();
    rot.set_rotation(
        &gp::OZ,
        (degrees - start).to_radians(),
    );
    let mut rise = Trsf::new();
    rise.set_translation(&Vec3::new(
        0.0,
        0.0,
        risen(lead, growth, degrees) - risen(lead, growth, start),
    ));
    rise.multiplied(&rot)
}

pub fn thread_path(
    lead: f64,
    growth: f64,
    start: f64,
    stop: f64,
    radius: f64,
) -> Result<Wire, Refusal> {
    let cyl: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::Z, D::X),
        radius,
    )?));
    let a0 = start.to_radians();
    let a1 = stop.to_radians();
    let h0 = risen(lead, growth, start);
    let h1 = risen(lead, growth, stop);
    let slope = (lead + 2.0 * growth * start / 360.0) / (2.0 * PI);
    let poles = vec![
        Pnt2d::new(a0, h0),
        Pnt2d::new(0.5 * (a0 + a1), h0 + slope * 0.5 * (a1 - a0)),
        Pnt2d::new(a1, h1),
    ];
    let c2d: HCurve2d = Arc::new(Curve2d::Bezier(BezierCurve2d::new(poles)?));
    let edge = MakeEdge::pcurve(&c2d, &cyl)?.edge()?.clone();
    build_curve3d(&edge, 1e-9, Continuity::C1, 14, 0)?;
    Ok(MakeWire::from_edges(&[edge])?.wire()?.clone())
}

pub fn first_vertex(wire: &Wire) -> Result<Vertex, Refusal> {
    let edges = found(wire.as_shape(), ShapeEnum::Edge);
    let e0 = edges
        .first()
        .ok_or_else(|| Refusal("wire has no edge".into()))?;
    Ok(top_exp::first_vertex(&Edge::from_shape_unchecked(e0.clone()), false))
}

pub fn rim_sheets(spine: &Wire, faces: &[Face]) -> Result<Vec<Shape>, Refusal> {
    let face_shapes: Vec<Shape> = faces.iter().map(|f| f.clone().into_shape()).collect();
    let comp = compound(&face_shapes);
    let fb = FreeBounds::from_shape_shared(&comp, true, true, false);
    let rims = found(fb.get_closed_wires().as_shape(), ShapeEnum::Wire);
    if rims.is_empty() {
        return Err("leading faces have no closed boundary rim".into());
    }
    let v0 = first_vertex(spine)?;
    let mut sheets = Vec::with_capacity(rims.len());
    for rim in rims {
        let mut pipe = MakePipeShell::new(spine);
        pipe.set_mode_binormal(&gp::DZ)?;
        pipe.set_tolerance(1e-8, 1e-8, 1e-6);
        pipe.add_at(&rim, &v0, false, false)?;
        pipe.build()?;
        if !pipe.is_done() {
            return Err("MakePipeShell could not sweep the leading faces' rim".into());
        }
        sheets.push(pipe.shape().clone());
    }
    Ok(sheets)
}

pub fn sewn(pieces: &[Shape]) -> Result<Shape, Refusal> {
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for piece in pieces {
        sewing.add(piece)?;
    }
    sewing.perform()?;
    let mut solids = Vec::new();
    for sh_s in found(sewing.sewed_shape(), ShapeEnum::Shell) {
        let sh = Shell::from_shape_unchecked(sh_s);
        if !bt::is_closed(sh.as_shape()) {
            return Err("sewn swept rim and end faces did not close into a solid".into());
        }
        let mut solid = MakeSolid::from_shells(&[sh])?.solid().clone();
        let _ = orient_closed_solid(&mut solid);
        solids.push(outward(solid.as_shape())?);
    }
    if solids.is_empty() {
        return Err("sewn swept rim and end faces produced no solid".into());
    }
    if solids.len() == 1 {
        Ok(solids.into_iter().next().unwrap())
    } else {
        Ok(compound(&solids))
    }
}

pub fn piped(spine: &Wire, faces: &[Face], ends: &[Face]) -> Result<Shape, Refusal> {
    let mut pieces = rim_sheets(spine, faces)?;
    for f in faces {
        pieces.push(f.clone().into_shape());
    }
    for f in ends {
        pieces.push(f.clone().into_shape());
    }
    sewn(&pieces)
}

pub fn threaded(
    tool: &Shape,
    lead: f64,
    start: f64,
    stop: f64,
    cuts: &[SplitCut],
    growth: f64,
    span: Option<f64>,
    whole: bool,
) -> Result<Vec<Shape>, Refusal> {
    let slope = (lead + 2.0 * growth * start / 360.0) / (2.0 * PI);
    let faces = leading_mode(tool, cuts, move |p| Vec3::new(-p.y(), p.x(), slope), whole)?;
    let face_shapes: Vec<Shape> = faces.iter().map(|f| f.clone().into_shape()).collect();
    let face_comp = compound(&face_shapes);
    let max_span = span.unwrap_or(SPAN);
    let spans = (((stop - start).abs() / max_span) - 1e-9).ceil().max(1.0) as usize;
    let mut swept = vec![tool.clone()];

    for k in 0..spans {
        let a = start + (stop - start) * k as f64 / spans as f64;
        let b = start + (stop - start) * (k + 1) as f64 / spans as f64;
        let path = thread_path(lead, growth, a, b, 1.0)?;
        let at_a = found_faces(&moved(&face_comp, &threaded_motion(lead, growth, start, a))?);
        let at_b = found_faces(&moved(&face_comp, &threaded_motion(lead, growth, start, b))?);
        if whole {
            swept.push(piped(&path, &at_a, &at_b)?);
        } else {
            for (fa, fb) in at_a.iter().zip(at_b.iter()) {
                swept.push(piped(&path, std::slice::from_ref(fa), std::slice::from_ref(fb))?);
            }
        }
    }
    Ok(swept)
}

pub fn screwed(
    tool: &Shape,
    lead: f64,
    start: f64,
    stop: f64,
    cuts: &[SplitCut],
) -> Result<Vec<Shape>, Refusal> {
    threaded(tool, lead, start, stop, cuts, 0.0, None, false)
}

pub fn screwed_opts(
    tool: &Shape,
    lead: f64,
    start: f64,
    stop: f64,
    cuts: &[SplitCut],
    span: Option<f64>,
    whole: bool,
) -> Result<Vec<Shape>, Refusal> {
    threaded(tool, lead, start, stop, cuts, 0.0, span, whole)
}

pub fn flat_contacts_turned(tool: &Shape, axis: Ax1) -> Result<Vec<SplitCut>, Refusal> {
    let d = Vec3::from_dir(axis.direction());
    let o = *axis.location();
    let mut cuts = Vec::new();
    for face in found_faces(tool) {
        let (Some(surf), loc) = bt::surface(&face) else {
            continue;
        };
        let Surface::Plane(pl) = &*surf else {
            continue;
        };
        let mut n = Vec3::from_dir(pl.axis().direction());
        n.transform(&loc.transformation());
        let m = n.crossed(&d);
        if m.magnitude() > 1e-9 {
            cuts.push(SplitCut::Global(plane(
                (o.x(), o.y(), o.z()),
                (m.x(), m.y(), m.z()),
            )?));
        }
    }
    Ok(cuts)
}

pub fn flat_contacts_screwed(tool: &Shape, lead: f64, reach: f64) -> Result<Vec<SplitCut>, Refusal> {
    let k = lead / (2.0 * PI);
    let mut cuts = Vec::new();
    for face in found_faces(tool) {
        let (Some(surf), loc) = bt::surface(&face) else {
            continue;
        };
        let Surface::Plane(pl) = &*surf else {
            continue;
        };
        let mut n = Vec3::from_dir(pl.axis().direction());
        n.transform(&loc.transformation());
        let m = n.crossed(&Vec3::new(0.0, 0.0, 1.0));
        let sq = m.square_magnitude();
        if sq > 1e-18 {
            let at = m.multiplied(-k * n.z() / sq);
            let cutter = plane_reach((at.x(), at.y(), at.z()), (m.x(), m.y(), m.z()), reach)?;
            cuts.push(SplitCut::Single(face, cutter));
        }
    }
    Ok(cuts)
}

pub fn united(pieces: &[Shape]) -> Result<Shape, Refusal> {
    if pieces.is_empty() {
        return Err("united requires at least one shape".into());
    }
    if pieces.len() == 1 {
        return Ok(pieces[0].clone());
    }
    let fuse = Fuse::new_multi(vec![pieces[0].clone()], pieces[1..].to_vec());
    if !fuse.is_done() {
        return Err("Fuse declined the tool and what its faces sweep".into());
    }
    // A union holds each of its arguments. When the swept pieces meet tangentially, the fuse can
    // acquire a self-intersection and lose material (OCCT 8.0.2 does the same on these pieces);
    // a result smaller than the solid it started from is refused rather than returned.
    let start = volume_properties(&pieces[0], false, false)?.mass().abs();
    let got = volume_properties(fuse.shape(), false, false)?.mass();
    if got < start * (1.0 - 1e-7) {
        return Err(format!(
            "Fuse lost material: the union ({got}) is smaller than the solid it started from ({start})"
        )
        .into());
    }
    Ok(fuse.shape().clone())
}

pub fn cut_all(block: &Shape, pieces: &[Shape]) -> Result<Shape, Refusal> {
    let mut cur = block.clone();
    for piece in pieces {
        cur = bop_cut(&cur, piece)?;
    }
    Ok(cur)
}

pub fn ring_sector(
    inner: f64,
    outer: f64,
    low: f64,
    high: f64,
    start_deg: f64,
    stop_deg: f64,
) -> Result<Shape, Refusal> {
    let a = start_deg.to_radians();
    let (s, c) = a.sin_cos();
    let pts = [
        Pnt::new(inner * c, inner * s, low),
        Pnt::new(outer * c, outer * s, low),
        Pnt::new(outer * c, outer * s, high),
        Pnt::new(inner * c, inner * s, high),
    ];
    let face = polygon_face(&pts)?;
    revolve(
        face.as_shape(),
        gp::OZ,
        (stop_deg - start_deg).to_radians(),
    )
}

pub fn unified(shape: &Shape) -> Shape {
    let mut u = UnifySameDomain::from_shape(shape.clone(), true, true, true);
    u.build();
    u.shape().clone()
}

