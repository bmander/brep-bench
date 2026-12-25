//! NIST CTC-04: machined flanged plate with 30 countersunk bolt holes, 2 dowel holes, ball-end
//! milled top pockets and under-body pockets with 45° mouth chamfers, front slot, two grooved &
//! drilled lower bosses, and two 22° leaning drilled/counterbored bosses.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_brepbuilder2::modifier::Transform;
use occt_fillet::{MakeChamfer, MakeFillet};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, Trsf, Vec3};
use occt_topo::{Edge, Shape};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const POINT: f64 = 59.0;

const PLATE_PLAN: [[f64; 2]; 8] = [
    [-250.0, 0.0],
    [250.0, 0.0],
    [250.0, 400.0],
    [175.0, 530.0],
    [175.0, 780.0],
    [-175.0, 780.0],
    [-175.0, 530.0],
    [-250.0, 400.0],
];
const PLATE_CORNER: f64 = 25.0;
const PLATE: f64 = 30.0;

const BODY_INSET: f64 = 55.0;
const BODY_CORNER: f64 = 13.0;
const BODY_FLOOR: f64 = -40.0;
const BODY_ROUND: f64 = 5.0;

const BOLTS: [[f64; 2]; 15] = [
    [35.0, 20.0],
    [110.0, 20.0],
    [185.0, 20.0],
    [230.0, 60.0],
    [230.0, 135.0],
    [230.0, 210.0],
    [230.0, 285.0],
    [230.0, 360.0],
    [207.0, 435.0],
    [169.0, 500.0],
    [155.0, 560.0],
    [155.0, 635.0],
    [155.0, 710.0],
    [110.0, 760.0],
    [35.0, 760.0],
];
const BOLT: f64 = 7.0;
const COUNTERSINK: f64 = 10.0;

const DOWELS: [[f64; 2]; 2] = [[223.588, 25.0], [-148.588, 752.095]];
const DOWEL: f64 = 6.05;
const DOWEL_DEPTH: f64 = 15.0;

fn top_pocket_walls() -> [[f64; 2]; 6] {
    let (x, y) = (115.0, 491.987169669);
    [
        [40.0, 87.702],
        [180.0, 87.702],
        [180.0, y - (180.0 - x) * 130.0 / 75.0],
        [x, y],
        [x, 687.702],
        [40.0, 687.702],
    ]
}
const TOP_FLOOR: f64 = 14.189;
const MILL: f64 = 5.0;

const UNDER_POCKET: [[f64; 2]; 6] = [
    [79.0, 273.0],
    [154.0, 273.0],
    [154.0, 338.0],
    [132.0, 403.0],
    [101.0, 403.0],
    [79.0, 338.0],
];
const UNDER_CEILING: f64 = -13.75;
const UNDER_CHAMFER: f64 = 5.0;

const SLOT: f64 = 25.0;
const SLOT_END: f64 = 205.0;
const SLOT_CEILING: f64 = -14.875;
const SLOT_ROUND: f64 = 2.5;

const LOWER: [f64; 4] = [40.0, 305.0, 455.0, -90.0];
const LOWER_PITCH: f64 = 200.0;
const LOWER_CORNER: f64 = 4.0;
const LOWER_ROOT: f64 = 4.0;
const GROOVE: f64 = 12.5;
const GROOVE_TOP: f64 = -65.0;
const LOWER_HOLES: [[f64; 2]; 6] = [
    [26.25, 335.0],
    [26.25, 380.0],
    [26.25, 425.0],
    [-26.25, 335.0],
    [-26.25, 380.0],
    [-26.25, 425.0],
];
const LOWER_HOLE: f64 = 3.325;
const LOWER_HOLE_DEPTH: f64 = 25.0;
const CROSS_HOLE: [f64; 3] = [402.5, -78.0, 5.0];

const LEAN_SIDES: [f64; 2] = [65.0, 125.0];
const LEAN_END: f64 = 105.0;
const LEAN_FROM: f64 = 225.0;
const LEAN: f64 = 22.0;
const LEAN_ROOT: f64 = 5.0;
const LEAN_HOLES: [(f64, &[(f64, f64)]); 4] = [
    (0.0, &[(5.1, 30.0)]),
    (30.0, &[(10.0, 20.0), (6.0, 40.0)]),
    (65.0, &[(10.0, 20.0), (6.0, 40.0)]),
    (95.0, &[(5.1, 30.0)]),
];

type Corner = ([f64; 2], f64);

fn pnt(p: [f64; 3]) -> Pnt {
    Pnt::new(p[0], p[1], p[2])
}

fn dir(d: [f64; 3]) -> Result<Dir, Refusal> {
    Ok(Dir::new(d[0], d[1], d[2])?)
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

fn mirror_x(s: &Shape) -> Result<Shape, Refusal> {
    let t = Trsf::mirror_ax2(&Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), Dir::DX));
    let tr = Transform::new(s, &t, true)?;
    Ok(tr.shape()?.clone())
}

fn keep_half(shape: &Shape, on: [f64; 3], keep_normal: [f64; 3]) -> Result<Shape, Refusal> {
    let n = dir(keep_normal)?;
    let axes = Ax2::from_pnt_dir(pnt(on), n);
    let vx = axes.x_direction();
    let vy = axes.y_direction();
    let half_w = 1200.0;
    let depth = 2400.0;
    let corner = Pnt::new(
        on[0] - half_w * (vx.x() + vy.x()),
        on[1] - half_w * (vx.y() + vy.y()),
        on[2] - half_w * (vx.z() + vy.z()),
    );
    let h = box_axes(Ax2::new(corner, n, *vx)?, 2.0 * half_w, 2.0 * half_w, depth)?;
    common(shape, &h)
}

fn rounded(corners: &[[f64; 2]], r: f64) -> Vec<Corner> {
    corners.iter().map(|&p| (p, r)).collect()
}

fn inset(corners: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = corners.len();
    let side = |k: usize| {
        let (a, b) = (corners[k], corners[(k + 1) % n]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        ([a[0] - t[1] * d, a[1] + t[0] * d], t)
    };
    (0..n)
        .map(|k| {
            let ((p, u), (q, v)) = (side((k + n - 1) % n), side(k));
            let s = ((q[0] - p[0]) * v[1] - (q[1] - p[1]) * v[0]) / (u[0] * v[1] - u[1] * v[0]);
            [p[0] + s * u[0], p[1] + s * u[1]]
        })
        .collect()
}

/// Build planar face in `z = z` from sharp vertices with per-corner fillet radii.
fn rounded_outline_edges(corners: &[Corner], z: f64) -> Result<Vec<Edge>, Refusal> {
    let n = corners.len();
    let along = |a: [f64; 2], b: [f64; 2]| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let ends: Vec<([f64; 2], [f64; 2], Option<([f64; 2], f64, f64, bool)>)> = (0..n)
        .map(|k| {
            let (p, r) = corners[k];
            if r <= 0.0 {
                return (p, p, None);
            }
            let d1 = along(corners[(k + n - 1) % n].0, p);
            let d2 = along(p, corners[(k + 1) % n].0);
            let turn = (d1[0] * d2[1] - d1[1] * d2[0]).atan2(d1[0] * d2[0] + d1[1] * d2[1]);
            let t = r * (turn.abs() / 2.0).tan();
            let s = [p[0] - d1[0] * t, p[1] - d1[1] * t];
            let e = [p[0] + d2[0] * t, p[1] + d2[1] * t];
            let toward = if turn > 0.0 {
                [-d1[1], d1[0]]
            } else {
                [d1[1], -d1[0]]
            };
            let c = [s[0] + toward[0] * r, s[1] + toward[1] * r];
            let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
            let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
            (s, e, Some((c, a0, a1, turn > 0.0)))
        })
        .collect();

    let mut edges = Vec::new();
    for k in 0..n {
        let (_, e, arc) = ends[k];
        if let Some((c, a0, a1, ccw)) = arc {
            let r = corners[k].1;
            let ax2 = Ax2::new(Pnt::new(c[0], c[1], z), Dir::DZ, Dir::DX)?;
            let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
            let edge = if ccw {
                let d = (a1 - a0).rem_euclid(TAU);
                MakeEdge::curve_params(&circ, a0, a0 + d)?.edge()?.clone()
            } else {
                let d = (a0 - a1).rem_euclid(TAU);
                MakeEdge::curve_params(&circ, a1, a1 + d)?
                    .edge()?
                    .clone()
                    .reversed()
            };
            edges.push(edge);
        }
        let s = ends[(k + 1) % n].0;
        if (s[0] - e[0]).hypot(s[1] - e[1]) > 1e-12 {
            edges.push(
                MakeEdge::from_points(&Pnt::new(e[0], e[1], z), &Pnt::new(s[0], s[1], z))?
                    .edge()?
                    .clone(),
            );
        }
    }
    Ok(edges)
}

fn prism_xy(edges: &[Edge], z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let wire = MakeWire::from_edges(edges)?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, z0),
        Dir::DZ,
        Dir::DX,
    )?)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    extrude(face.as_shape(), Vec3::new(0.0, 0.0, z1 - z0))
}

fn inside_plate(x: f64, y: f64, margin: f64) -> bool {
    let ax = x.abs();
    if y <= margin || y >= 780.0 - margin || ax >= 250.0 - margin {
        return false;
    }
    if y > 530.0 {
        return ax < 175.0 - margin;
    }
    let slant = (130.0 * (ax - 175.0) + 75.0 * (y - 530.0)) / 130.0_f64.hypot(75.0);
    slant < -margin
}

fn plate_and_body() -> Result<Shape, Refusal> {
    let plate = prism_xy(
        &rounded_outline_edges(&rounded(&PLATE_PLAN, PLATE_CORNER), 0.0)?,
        0.0,
        PLATE,
    )?;
    let body_plan = rounded(&inset(&PLATE_PLAN, BODY_INSET), BODY_CORNER);
    let body_raw = prism_xy(
        &rounded_outline_edges(&body_plan, BODY_FLOOR)?,
        BODY_FLOOR,
        0.0,
    )?;
    let floor_edges: Vec<Edge> = all_edges(&body_raw)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|m| (m.z() - BODY_FLOOR).abs() < 1e-2))
        .collect();
    let body = fillet_edges(&body_raw, &floor_edges, BODY_ROUND)?;
    let part = fuse(&plate, &body)?;
    let root_edges: Vec<Edge> = all_edges(&part)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|m| m.z().abs() < 1e-2 && inside_plate(m.x(), m.y(), 20.0))
        })
        .collect();
    fillet_edges(&part, &root_edges, BODY_ROUND)
}

/// The prism a pocket is milled as: the walls' outline, every corner rounded `r`, from its end
/// (floor or ceiling) at `end` out past the face it opens on, at `open`. The end's rim is rounded
/// `r` on the part afterwards, as a ball-end mill of radius `r` leaves it.
fn pocket(walls: &[[f64; 2]], r: f64, end: f64, open: f64) -> Result<Shape, Refusal> {
    let (z0, z1) = if open > end { (end, open) } else { (open, end) };
    prism_xy(&rounded_outline_edges(&rounded(walls, r), z0)?, z0, z1)
}

fn under_pocket() -> Result<Shape, Refusal> {
    pocket(
        &UNDER_POCKET,
        MILL,
        UNDER_CEILING,
        BODY_FLOOR - 2.0 * UNDER_CHAMFER,
    )
}

fn slot() -> Result<Shape, Refusal> {
    let w = SLOT;
    let z0 = BODY_FLOOR - 2.0 * SLOT_ROUND;
    let z1 = SLOT_CEILING;
    let ax2 = Ax2::new(Pnt::new(0.0, SLOT_END, z0), Dir::DZ, Dir::DX)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, w)?));
    let edges = vec![
        MakeEdge::from_points(&Pnt::new(-w, 40.0, z0), &Pnt::new(w, 40.0, z0))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(w, 40.0, z0), &Pnt::new(w, SLOT_END, z0))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&circ, 0.0, PI)?.edge()?.clone(),
        MakeEdge::from_points(&Pnt::new(-w, SLOT_END, z0), &Pnt::new(-w, 40.0, z0))?
            .edge()?
            .clone(),
    ];
    let raw = prism_xy(&edges, z0, z1)?;
    let top_edges: Vec<Edge> = all_edges(&raw)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|m| (m.z() - z1).abs() < 1e-2))
        .collect();
    fillet_edges(&raw, &top_edges, SLOT_ROUND)
}

fn turned(entry: [f64; 3], axis: [f64; 3], meridian: &[[f64; 2]]) -> Result<Shape, Refusal> {
    let a = unit(axis);
    let side = if a[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(cross(a, side), a));
    let pts: Vec<Pnt> = meridian
        .iter()
        .map(|&[r, s]| pnt(add(add(entry, scale(a, s)), scale(u, r))))
        .collect();
    let face = polygon_face(&pts)?;
    revolve(face.as_shape(), Ax1::new(pnt(entry), dir(a)?), TAU)
}

fn drilled(bores: &[(f64, f64)]) -> Vec<[f64; 2]> {
    let mut m = vec![[0.0, -1.0]];
    let (mut depth, mut radius) = (-1.0, 0.0);
    for &(r, d) in bores {
        m.push([r, depth]);
        m.push([r, d]);
        (depth, radius) = (d, r);
    }
    m.push([0.0, depth + radius / POINT.to_radians().tan()]);
    m
}

fn lower_boss() -> Result<Shape, Refusal> {
    let [w, y0, y1, bottom] = LOWER;
    let corners = rounded(&[[-w, y0], [w, y0], [w, y1], [-w, y1]], LOWER_CORNER);
    let stock = prism_xy(
        &rounded_outline_edges(&corners, bottom)?,
        bottom,
        BODY_FLOOR + 2.0,
    )?;

    // Longitudinal groove
    let (gy, under) = (y0 - 5.0, bottom - 1.0);
    let ax_g = Ax2::new(Pnt::new(0.0, gy, GROOVE_TOP), Dir::DY, Dir::DX)?;
    let cg: HCurve = Arc::new(Curve::Circle(Circle::new(ax_g, GROOVE)?));
    // Ax2(origin, +Y, +X) has y_dir = +Y × +X = -Z, so theta in [-PI, 0] has sin(theta) <= 0 -> +Z!
    let g_edges = vec![
        MakeEdge::from_points(&Pnt::new(-GROOVE, gy, under), &Pnt::new(GROOVE, gy, under))?
            .edge()?
            .clone(),
        MakeEdge::from_points(
            &Pnt::new(GROOVE, gy, under),
            &Pnt::new(GROOVE, gy, GROOVE_TOP),
        )?
        .edge()?
        .clone(),
        MakeEdge::curve_params(&cg, -PI, 0.0)?
            .edge()?
            .clone()
            .reversed(),
        MakeEdge::from_points(
            &Pnt::new(-GROOVE, gy, GROOVE_TOP),
            &Pnt::new(-GROOVE, gy, under),
        )?
        .edge()?
        .clone(),
    ];
    let g_wire = MakeWire::from_edges(&g_edges)?.wire()?.clone();
    let g_pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, gy, 0.0),
        Dir::DY,
        Dir::DX,
    )?)));
    let g_face = MakeFace::surface_wire(&g_pl, &g_wire, true)?
        .face_result()?
        .clone();
    let groove = extrude(g_face.as_shape(), Vec3::new(0.0, y1 - y0 + 10.0, 0.0))?;
    let mut boss = cut(&stock, &groove)?;

    for [x, y] in LOWER_HOLES {
        let bore = drilled(&[(LOWER_HOLE, LOWER_HOLE_DEPTH)]);
        let hole = turned([x, y, bottom], [0.0, 0.0, 1.0], &bore)?;
        boss = cut(&boss, &hole)?;
    }
    let [cy, cz, cr] = CROSS_HOLE;
    let across = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-w - 1.0, cy, cz), Dir::DX),
        cr,
        2.0 * w + 2.0,
    )?;
    let boss = cut(&boss, &across)?;

    Ok(boss)
}

fn leaning_boss() -> Result<(Shape, Vec<Shape>), Refusal> {
    let [x0, x1] = LEAN_SIDES;
    let (c, r) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0);
    let (far, bottom) = (LEAN_FROM + 15.0, -110.0);
    let ax_arc = Ax2::new(Pnt::new(c, LEAN_END, bottom), Dir::DZ, Dir::DX)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax_arc, r)?));
    let edges = vec![
        MakeEdge::from_points(&Pnt::new(x1, LEAN_END, bottom), &Pnt::new(x1, far, bottom))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(x1, far, bottom), &Pnt::new(x0, far, bottom))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(x0, far, bottom), &Pnt::new(x0, LEAN_END, bottom))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&circ, PI, TAU)?.edge()?.clone(),
    ];
    let stock = prism_xy(&edges, bottom, BODY_FLOOR + 2.0)?;
    let (s, co) = LEAN.to_radians().sin_cos();
    let (on, up) = ([0.0, LEAN_FROM, BODY_FLOOR], [0.0, -s, co]);
    let boss = keep_half(&stock, on, up)?;

    let foot = [c, LEAN_END, BODY_FLOOR - (LEAN_FROM - LEAN_END) * s / co];
    let slope = [0.0, co, s];
    let mut holes = Vec::with_capacity(LEAN_HOLES.len());
    for &(along, bores) in &LEAN_HOLES {
        holes.push(turned(add(foot, scale(slope, along)), up, &drilled(bores))?);
    }
    Ok((boss, holes))
}

pub fn build() -> Result<Shape, Refusal> {
    let mut part = plate_and_body()?;

    let bolt = turned(
        [0.0, 0.0, PLATE],
        [0.0, 0.0, -1.0],
        &[
            [0.0, -1.0],
            [COUNTERSINK + 1.0, -1.0],
            [BOLT, COUNTERSINK - BOLT],
            [BOLT, PLATE + 1.0],
            [0.0, PLATE + 1.0],
        ],
    )?;
    for [x, y] in BOLTS {
        for sx in [x, -x] {
            let b = translate(&bolt, sx, y, 0.0)?;
            part = cut(&part, &b)?;
        }
    }
    for [x, y] in DOWELS {
        let dowel = turned(
            [x, y, 0.0],
            [0.0, 0.0, 1.0],
            &drilled(&[(DOWEL, DOWEL_DEPTH)]),
        )?;
        part = cut(&part, &dowel)?;
    }

    let top = pocket(&top_pocket_walls(), MILL, TOP_FLOOR, PLATE + 1.0)?;
    let under = under_pocket()?;
    for p in [&top, &under] {
        part = cut(&part, p)?;
        part = cut(&part, &mirror_x(p)?)?;
    }
    // The pockets' floor and ceiling rims, rounded as the ball-end mill leaves them.
    let rims: Vec<Edge> = all_edges(&part)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|m| {
                (m.z() - TOP_FLOOR).abs() < 1e-6 || (m.z() - UNDER_CEILING).abs() < 1e-6
            })
        })
        .collect();
    part = fillet_edges(&part, &rims, MILL)?;
    // The under pockets' mouths, chamfered 45°.
    let mouths: Vec<Edge> = all_edges(&part)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|m| {
                let ax = m.x().abs();
                (m.z() - BODY_FLOOR).abs() < 1e-6
                    && ax > UNDER_POCKET[0][0] - UNDER_CHAMFER
                    && ax < UNDER_POCKET[1][0] + UNDER_CHAMFER
                    && m.y() > UNDER_POCKET[0][1] - UNDER_CHAMFER
                    && m.y() < UNDER_POCKET[3][1] + UNDER_CHAMFER
            })
        })
        .collect();
    let mut mouth = MakeChamfer::new(part.clone());
    for e in &mouths {
        mouth.add_sym(UNDER_CHAMFER, e);
    }
    mouth.build();
    if !mouth.is_done() {
        return Err(format!(
            "MakeChamfer could not chamfer the under pockets' mouths: {:?}",
            mouth.last_error()
        )
        .into());
    }
    part = mouth.shape()?.clone();
    part = cut(&part, &slot()?)?;

    let lboss = lower_boss()?;
    for dy in [0.0, LOWER_PITCH] {
        part = fuse(&part, &translate(&lboss, 0.0, dy, 0.0)?)?;
    }
    let (rboss, rholes) = leaning_boss()?;
    part = fuse(&part, &rboss)?;
    part = fuse(&part, &mirror_x(&rboss)?)?;

    // The bosses' roots on the body's floor: the lower bosses' rounded rectangles, and the
    // leaning bosses' U-shapes up to where their leaning faces meet the floor.
    let [w, y0, y1, _] = LOWER;
    let [x0, x1] = LEAN_SIDES;
    let (lean_r, lean_c) = ((x1 - x0) / 2.0, (x0 + x1) / 2.0);
    let mut roots = MakeFillet::new(part.clone());
    for e in all_edges(&part) {
        let Some(m) = edge_midpoint(&e) else { continue };
        if (m.z() - BODY_FLOOR).abs() > 1e-6 {
            continue;
        }
        let ax = m.x().abs();
        let lower = ax <= w + 1e-6
            && [0.0, LOWER_PITCH]
                .iter()
                .any(|dy| m.y() >= y0 + dy - 1e-6 && m.y() <= y1 + dy + 1e-6);
        let leaning = (ax - lean_c).abs() <= lean_r + 1e-6
            && m.y() >= LEAN_END - lean_r - 1e-6
            && m.y() < LEAN_FROM - 1.0;
        if lower {
            roots.add_radius(LOWER_ROOT, &e);
        } else if leaning {
            roots.add_radius(LEAN_ROOT, &e);
        }
    }
    roots.build();
    if !roots.is_done() {
        return Err(format!(
            "MakeFillet could not round the bosses' roots: {:?}",
            roots.last_error()
        )
        .into());
    }
    part = roots.shape()?.clone();
    for h in &rholes {
        part = cut(&part, h)?;
        part = cut(&part, &mirror_x(h)?)?;
    }
    Ok(part)
}
