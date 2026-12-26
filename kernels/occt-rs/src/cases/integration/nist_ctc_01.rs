//! NIST CTC-01: machined dog-bone plate with V-notches, slot notches, 4 lugs whose root rounds
//! mitre at the lugs' corners and end on the waist walls, a hexagonal boss with a chamfered top and
//! a round foot that mitres at its corners, through holes/slot/window, and two 118° side drills.
//! The rounds and the chamfer are MakeFillet's and MakeChamfer's.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_fillet::MakeFillet;
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3};
use occt_topo::{Edge, Shape};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

const TOP: f64 = 0.0;
const UNDER: f64 = -50.0;
const FOOT: f64 = -100.0;

const V_AT: [f64; 2] = [-110.0, 110.0];
const V_TIP: f64 = 10.0;
const V_DEPTH: f64 = 30.0;
const V_FLANK: f64 = PI / 3.0;

const SLOT_AT: [f64; 2] = [150.0, -150.0];
const SLOT_HALF: f64 = 42.5;
const SLOT_DEPTH: f64 = 25.0;
const SLOT_CORNER: f64 = 10.0;

const BOLT: [f64; 2] = [160.0, 45.0];
const BOLT_R: f64 = 12.5;
const LUG_HOLE: [f64; 2] = [325.0, 175.0];
const LUG_HOLE_R: f64 = 17.5;

const OBROUND: [f64; 2] = [-325.0, -245.0];
const OBROUND_R: f64 = 20.0;
const WINDOW: [[f64; 2]; 2] = [[235.0, -25.0], [335.0, 25.0]];
const WINDOW_R: f64 = 10.0;

const LUG_ROUND: f64 = 10.0;

const HEX_FLATS: f64 = 100.0;
const HEX_CORNER: f64 = 57.735;
const HEX_HEIGHT: f64 = 50.0;
const HEX_CHAMFER: f64 = 5.0;
const HEX_ROUND: f64 = 5.0;

const DRILL_X: [f64; 2] = [-30.0, 30.0];
const DRILL_Z: f64 = -25.0;
const DRILL_R: f64 = 10.0;
const DRILL_DEPTH: f64 = 45.0;
const DRILL_POINT: f64 = 118.0 * PI / 180.0;
const FRONT: f64 = -125.0;

type Corner = ([f64; 2], Option<[f64; 2]>);

/// Shorter circular arc in `z = z` about `c` from `p` to `q`.
fn arc_xy(c: [f64; 2], p: [f64; 2], q: [f64; 2], z: f64) -> Result<Edge, Refusal> {
    let r = (p[0] - c[0]).hypot(p[1] - c[1]);
    let a = (p[1] - c[1]).atan2(p[0] - c[0]);
    let b = (q[1] - c[1]).atan2(q[0] - c[0]);
    let d = (b - a).rem_euclid(TAU);
    let ax2 = Ax2::new(Pnt::new(c[0], c[1], z), Dir::DZ, Dir::DX)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
    if d <= PI {
        Ok(MakeEdge::curve_params(&circ, a, a + d)?.edge()?.clone())
    } else {
        Ok(MakeEdge::curve_params(&circ, b, b + TAU - d)?
            .edge()?
            .clone()
            .reversed())
    }
}

fn walk_xy(corners: &[Corner], z: f64) -> Result<Vec<Edge>, Refusal> {
    let n = corners.len();
    let mut edges = Vec::with_capacity(n);
    for k in 0..n {
        let (p, c) = corners[k];
        let q = corners[(k + 1) % n].0;
        match c {
            None => {
                if (q[0] - p[0]).hypot(q[1] - p[1]) > 1e-12 {
                    edges.push(
                        MakeEdge::from_points(&Pnt::new(p[0], p[1], z), &Pnt::new(q[0], q[1], z))?
                            .edge()?
                            .clone(),
                    );
                }
            }
            Some(c) => edges.push(arc_xy(c, p, q, z)?),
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

fn v_notch(x: f64) -> [Corner; 4] {
    let (tip, edge) = (FRONT + V_DEPTH, FRONT);
    let (s, c) = (V_FLANK - FRAC_PI_2).sin_cos();
    let touch = [V_TIP * c, tip - V_TIP * s];
    let out = touch[0] + (touch[1] - edge) / V_FLANK.tan();
    [
        ([x - out, edge], None),
        ([x - touch[0], touch[1]], Some([x, tip])),
        ([x + touch[0], touch[1]], None),
        ([x + out, edge], None),
    ]
}

fn slot_notch(x: f64) -> [Corner; 6] {
    let (edge, floor, r, h) = (-FRONT, -FRONT - SLOT_DEPTH, SLOT_CORNER, SLOT_HALF);
    [
        ([x + h, edge], None),
        ([x + h, floor + r], Some([x + h - r, floor + r])),
        ([x + h - r, floor], None),
        ([x - h + r, floor], Some([x - h + r, floor + r])),
        ([x - h, floor + r], None),
        ([x - h, edge], None),
    ]
}

fn outline() -> Vec<Corner> {
    let mut o: Vec<Corner> = vec![
        ([-400.0, 175.0], None),
        ([-400.0, -175.0], Some([-350.0, -175.0])),
        ([-350.0, -225.0], None),
        ([-300.0, -225.0], Some([-300.0, -175.0])),
        ([-250.0, -175.0], None),
        ([-250.0, -150.0], Some([-225.0, -150.0])),
        ([-225.0, -125.0], None),
    ];
    o.extend(v_notch(V_AT[0]));
    o.extend(v_notch(V_AT[1]));
    o.extend([
        ([225.0, -125.0], Some([225.0, -150.0])),
        ([250.0, -150.0], None),
        ([250.0, -175.0], Some([300.0, -175.0])),
        ([300.0, -225.0], None),
        ([350.0, -225.0], Some([350.0, -175.0])),
        ([400.0, -175.0], None),
        ([400.0, 175.0], None),
        ([350.0, 225.0], None),
        ([300.0, 225.0], Some([300.0, 175.0])),
        ([250.0, 175.0], None),
        ([250.0, 150.0], Some([225.0, 150.0])),
        ([225.0, 125.0], None),
    ]);
    o.extend(slot_notch(SLOT_AT[0]));
    o.extend(slot_notch(SLOT_AT[1]));
    o.extend([
        ([-225.0, 125.0], Some([-225.0, 150.0])),
        ([-250.0, 150.0], None),
        ([-250.0, 175.0], Some([-300.0, 175.0])),
        ([-300.0, 225.0], None),
        ([-350.0, 225.0], Some([-350.0, 175.0])),
    ]);
    o
}

fn four(p: [f64; 2]) -> [[f64; 2]; 4] {
    [[p[0], p[1]], [-p[0], p[1]], [-p[0], -p[1]], [p[0], -p[1]]]
}

fn obround_tool(z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let [a, b] = OBROUND;
    let r = OBROUND_R;
    let ax_b = Ax2::new(Pnt::new(b, 0.0, z0), Dir::DZ, Dir::DX)?;
    let ax_a = Ax2::new(Pnt::new(a, 0.0, z0), Dir::DZ, Dir::DX)?;
    let cb: HCurve = Arc::new(Curve::Circle(Circle::new(ax_b, r)?));
    let ca: HCurve = Arc::new(Curve::Circle(Circle::new(ax_a, r)?));
    let edges = vec![
        MakeEdge::from_points(&Pnt::new(a, -r, z0), &Pnt::new(b, -r, z0))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&cb, -FRAC_PI_2, FRAC_PI_2)?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(b, r, z0), &Pnt::new(a, r, z0))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&ca, FRAC_PI_2, 1.5 * PI)?
            .edge()?
            .clone(),
    ];
    prism_xy(&edges, z0, z1)
}

fn window_tool(z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let ([x0, y0], [x1, y1], r) = (WINDOW[0], WINDOW[1], WINDOW_R);
    let edges = walk_xy(
        &[
            ([x0 + r, y0], None),
            ([x1 - r, y0], Some([x1 - r, y0 + r])),
            ([x1, y0 + r], None),
            ([x1, y1 - r], Some([x1 - r, y1 - r])),
            ([x1 - r, y1], None),
            ([x0 + r, y1], Some([x0 + r, y1 - r])),
            ([x0, y1 - r], None),
            ([x0, y0 + r], Some([x0 + r, y0 + r])),
        ],
        z0,
    )?;
    prism_xy(&edges, z0, z1)
}

fn plate() -> Result<Shape, Refusal> {
    let mut part = prism_xy(&walk_xy(&outline(), UNDER)?, UNDER, TOP)?;
    for c in four(BOLT) {
        let h = cylinder(
            Ax2::from_pnt_dir(Pnt::new(c[0], c[1], UNDER - 2.0), Dir::DZ),
            BOLT_R,
            TOP - UNDER + 4.0,
        )?;
        part = cut(&part, &h)?;
    }
    part = cut(&part, &obround_tool(UNDER - 2.0, TOP + 2.0)?)?;
    part = cut(&part, &window_tool(UNDER - 2.0, TOP + 2.0)?)?;
    Ok(part)
}

fn lug_outline(sx: f64, sy: f64) -> Vec<Corner> {
    if sx > 0.0 && sy > 0.0 {
        return vec![
            ([250.0, 125.0], None),
            ([400.0, 125.0], None),
            ([400.0, 175.0], None),
            ([350.0, 225.0], None),
            ([300.0, 225.0], Some([300.0, 175.0])),
            ([250.0, 175.0], None),
        ];
    }
    let m = |p: [f64; 2]| [sx * p[0], sy * p[1]];
    if sx * sy > 0.0 {
        // (-1, -1): reflection preserves CCW orientation
        vec![
            (m([250.0, 125.0]), None),
            (m([400.0, 125.0]), None),
            (m([400.0, 175.0]), Some(m([350.0, 175.0]))),
            (m([350.0, 225.0]), None),
            (m([300.0, 225.0]), Some(m([300.0, 175.0]))),
            (m([250.0, 175.0]), None),
        ]
    } else {
        // (-1, 1) and (1, -1): reflection flips orientation, so reverse walk to stay CCW
        vec![
            (m([250.0, 125.0]), None),
            (m([250.0, 175.0]), Some(m([300.0, 175.0]))),
            (m([300.0, 225.0]), None),
            (m([350.0, 225.0]), Some(m([350.0, 175.0]))),
            (m([400.0, 175.0]), None),
            (m([400.0, 125.0]), None),
        ]
    }
}

/// A lug below the plate, from the foot up to the plate's underside.
fn lug(sx: f64, sy: f64) -> Result<Shape, Refusal> {
    prism_xy(&walk_xy(&lug_outline(sx, sy), FOOT)?, FOOT, UNDER)
}

/// The hexagonal boss on the plate's top: across flats `HEX_FLATS`, a corner pointing along y.
fn hex_boss() -> Result<Shape, Refusal> {
    let r_hex = HEX_FLATS / 3.0_f64.sqrt();
    let yc = HEX_CORNER - r_hex;
    let pts: Vec<Pnt> = (0..6)
        .map(|k| {
            let a = FRAC_PI_2 + (k as f64) * PI / 3.0;
            Pnt::new(r_hex * a.cos(), yc + r_hex * a.sin(), TOP)
        })
        .collect();
    let edges: Vec<Edge> = (0..6)
        .map(|k| {
            Ok(MakeEdge::from_points(&pts[k], &pts[(k + 1) % 6])?
                .edge()?
                .clone())
        })
        .collect::<Result<_, Refusal>>()?;
    prism_xy(&edges, TOP, TOP + HEX_HEIGHT)
}

fn side_drill_parts(x: f64) -> Result<(Shape, Shape), Refusal> {
    let (start, full) = (FRONT - 5.0, FRONT + DRILL_DEPTH);
    let cone_h = DRILL_R / (DRILL_POINT / 2.0).tan();
    let cyl = cylinder(
        Ax2::from_pnt_dir(Pnt::new(x, start, DRILL_Z), Dir::DY),
        DRILL_R,
        full - start,
    )?;
    let tip = cone(
        Ax2::from_pnt_dir(Pnt::new(x, full, DRILL_Z), Dir::DY),
        DRILL_R,
        0.0,
        cone_h,
    )?;
    Ok((cyl, tip))
}

pub fn build() -> Result<Shape, Refusal> {
    let mut part = plate()?;
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        part = fuse(&part, &lug(sx, sy)?)?;
    }
    part = fuse(&part, &hex_boss()?)?;
    let top_rim: Vec<Edge> = all_edges(&part)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|m| (m.z() - (TOP + HEX_HEIGHT)).abs() < 1e-6))
        .collect();
    part = chamfer_edges(&part, &top_rim, HEX_CHAMFER)?;

    // The roots: the boss's foot all round, and each lug's two inner walls under the plate. A
    // lug's walls meet at a sharp corner, where their rounds mitre; the wall facing the waist
    // runs on until the waist's curved wall cuts its round off.
    let mut roots = MakeFillet::new(part.clone());
    for e in all_edges(&part) {
        let Some(m) = edge_midpoint(&e) else { continue };
        let (ax, ay) = (m.x().abs(), m.y().abs());
        if (m.z() - TOP).abs() < 1e-6
            && m.x()
                .hypot(m.y() - (HEX_CORNER - HEX_FLATS / 3.0_f64.sqrt()))
                < HEX_CORNER
        {
            roots.add_radius(HEX_ROUND, &e);
        } else if (m.z() - UNDER).abs() < 1e-6
            && (((ay - 125.0).abs() < 1e-6 && ax > 250.0 && ax < 400.0)
                || ((ax - 250.0).abs() < 1e-6 && ay > 125.0 && ay < 150.0))
        {
            roots.add_radius(LUG_ROUND, &e);
        }
    }
    roots.build();
    if !roots.is_done() {
        return Err(format!(
            "MakeFillet could not round the roots: {:?}",
            roots.last_error()
        )
        .into());
    }
    part = roots.shape()?.clone();

    for c in four(LUG_HOLE) {
        let h = cylinder(
            Ax2::from_pnt_dir(Pnt::new(c[0], c[1], FOOT - 1.0), Dir::DZ),
            LUG_HOLE_R,
            TOP - FOOT + 2.0,
        )?;
        part = cut(&part, &h)?;
    }
    for x in DRILL_X {
        let (cyl, tip) = side_drill_parts(x)?;
        part = cut(&part, &cyl)?;
        part = cut(&part, &tip)?;
    }
    Ok(part)
}
