//! NIST CTC-05: turned and machined stepped shaft rising from a hub on a wide flange with
//! cross-bar, crowned blend, leaning winged block, counterbored bolt circle, slots, cross-holes,
//! and engraved glyphs. Dimensions are stated in inches and built in millimetres (× 25.4).

use crate::helpers::*;
use crate::Refusal;
use occt_bop::Cut;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, Vec3};
use occt_topo::{Edge, Face, Shape};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

const IN: f64 = 25.4;

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

const ROUND: f64 = 0.25;

const FLANGE_RADIUS: f64 = 11.0;
const FLANGE_TOP: f64 = 1.0;
const FLAT_X: f64 = 10.375;

const HUB_RADIUS: f64 = 6.0;
const HUB_TOP: f64 = 5.0;
const HUB_CHAMFER: f64 = 0.25;

const BORE_RADIUS: f64 = 5.0;
const BORE_TOP: f64 = 4.0;
const BORE_CHAMFER: f64 = 0.375;

const BAR_HALF: f64 = 2.75;
const CROWN_RADIUS: f64 = 8.0;
const CROWN_AXIS: f64 = -5.75;
const BAR_FLAT: f64 = 2.15;
const BAR_REACH: f64 = 10.6;

const BLOCK_TOP: f64 = 11.0;
const LEAN: f64 = 12.5;
const FRONT_Y: f64 = -3.33;
const WING: f64 = 2.0;
const WING_X: f64 = 3.5;
const MIDDLE_X: f64 = 2.5;
const BACK_Y: f64 = -2.0;
const BACK_RADIUS: f64 = 5.0;
const BLOCK_FOOT: f64 = 4.5;
const BLOCK_REACH: f64 = 11.5;

const SHAFT_RADIUS: f64 = 1.25;
const SHAFT_TOP: f64 = 19.0;
const SHAFT_CHAMFER: f64 = 0.25;

const POINT: f64 = 59.0;

const HOLES: [[f64; 2]; 10] = [
    [7.577722283, 4.375],
    [4.374518945, 7.578],
    [0.0, 8.75],
    [-4.374518945, 7.578],
    [-7.577722283, 4.375],
    [-7.577722283, -4.375],
    [-4.374518945, -7.578],
    [0.0, -8.75],
    [4.374518945, -7.578],
    [7.577722283, -4.375],
];
const HOLE_RADIUS: f64 = 0.375;
const COUNTERBORE_RADIUS: f64 = 0.75;
const COUNTERBORE_FLOOR: f64 = 0.5;

const SLOT_HALF: f64 = 0.75;
const SLOT_END: f64 = 8.0;
const SLOT_FLOOR: f64 = 1.8;
const SLOT_HOLES: [f64; 2] = [8.0, 9.25];
const SLOT_HOLE_RADIUS: f64 = 0.15625;
const SLOT_HOLE_DEPTH: f64 = 0.6;

const CROSS: [[f64; 2]; 3] = [
    [-1.917754826, 6.75],
    [-1.612924665, 8.125],
    [-1.308094504, 9.5],
];
const CROSS_RADIUS: f64 = 0.21095;
const CROSS_DEPTH: f64 = 2.3;

type Corner = ([f64; 2], Option<([f64; 2], bool)>);

const ENGRAVED_FLOOR: f64 = 2.42;
const GLYPHS: [&[Corner]; 2] = [
    &[
        ([1.25, 8.635605704], None),
        ([1.25, 8.513460332], None),
        ([1.716101942, 8.513460332], None),
        ([1.716101942, 8.261126263], None),
        ([1.840551181, 8.261126263], None),
        ([1.840551181, 9.269128721], Some(([1.661546340, 9.269128721], true))),
        ([1.483054339, 9.255588449], None),
        ([1.483054339, 8.899216595], Some(([1.427491606, 8.904047806], false))),
        ([1.372172318, 8.896953147], None),
        ([1.372172318, 9.476144717], Some(([1.415186523, 9.476144717], false))),
        ([1.415186523, 9.519158922], None),
        ([1.840551181, 9.519158922], None),
        ([1.840551181, 9.642476437], None),
        ([1.415186523, 9.642476437], Some(([1.415186523, 9.477289914], true))),
        ([1.25, 9.477289914], None),
        ([1.25, 8.878845561], Some(([1.427616697, 8.907130030], true))),
        ([1.605233393, 8.878845561], None),
        ([1.605233393, 9.257851898], Some(([1.660760087, 9.257851898], false))),
        ([1.716101942, 9.253325001], None),
        ([1.716101942, 8.635605704], None),
    ],
    &[
        ([1.25, 10.5], None),
        ([1.25, 10.377854628], None),
        ([1.692656875, 10.377854628], Some(([1.692656875, 10.356599863], false))),
        ([1.707048149, 10.340958371], None),
        ([1.301945846, 9.968235731], Some(([1.388470152, 9.860126862], true))),
        ([1.388470152, 9.721656709], None),
        ([1.840551181, 9.721656709], None),
        ([1.840551181, 9.844974224], None),
        ([1.391411628, 9.844974224], Some(([1.390045901, 9.861241478], false))),
        ([1.378962663, 9.873226909], None),
        ([1.815987325, 10.277354916], Some(([1.728822506, 10.371615088], true))),
        ([1.728822506, 10.5], None),
    ],
];

enum Step {
    Line([f64; 2], [f64; 2]),
    Arc([f64; 2], f64, f64, f64),
}
use Step::{Arc as A, Line as L};

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn mm_pnt(p: [f64; 3]) -> Pnt {
    Pnt::new(p[0] * IN, p[1] * IN, p[2] * IN)
}

fn dir(d: [f64; 3]) -> Result<Dir, Refusal> {
    Ok(Dir::new(d[0], d[1], d[2])?)
}

/// Build a planar Face from `steps` in plane `o + p[0]*u + p[1]*v` (inch coords converted to mm).
/// Automatically orients every Arc edge to chain head-to-tail with its neighbours, and ensures
/// the resulting wire is counter-clockwise in `(u, v)` so `MakeFace` + `extrude` along `u × v`
/// always produces an outward-oriented solid.
fn section_face(
    o: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    steps: &[Step],
) -> Result<(Face, [f64; 3]), Refusal> {
    let n = cross(u, v);
    let dn = dir(n)?;
    let du = dir(u)?;
    let at = |p: [f64; 2]| {
        mm_pnt([
            o[0] + p[0] * u[0] + p[1] * v[0],
            o[1] + p[0] * u[1] + p[1] * v[1],
            o[2] + p[0] * u[2] + p[1] * v[2],
        ])
    };
    let step_pts = |s: &Step| -> ([f64; 2], [f64; 2]) {
        match *s {
            Step::Line(a, b) => (a, b),
            Step::Arc(c, r, a0, a1) => (
                [c[0] + r * a0.cos(), c[1] + r * a0.sin()],
                [c[0] + r * a1.cos(), c[1] + r * a1.sin()],
            ),
        }
    };
    let dist2 = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2);

    // Determine chained orientation of each step and signed 2D area to verify CCW winding
    let m = steps.len();
    let mut oriented: Vec<(usize, bool, [f64; 2], [f64; 2])> = Vec::with_capacity(m);
    for k in 0..m {
        let (p0, p1) = step_pts(&steps[k]);
        let rev = match steps[k] {
            Step::Line(_, _) => false,
            Step::Arc(_, _, _, _) => {
                // Match start of this arc to end of previous step (or end to start of next)
                let prev = if let Some(&(_, _, _, pe)) = oriented.last() {
                    Some(pe)
                } else if let Step::Line(_, pe) = steps[m - 1] {
                    Some(pe)
                } else {
                    None
                };
                if let Some(pe) = prev {
                    dist2(p1, pe) < dist2(p0, pe)
                } else if let Step::Line(ns, _) = steps[(k + 1) % m] {
                    dist2(p0, ns) < dist2(p1, ns)
                } else {
                    false
                }
            }
        };
        let (s, e) = if rev { (p1, p0) } else { (p0, p1) };
        oriented.push((k, rev, s, e));
    }

    // Check signed area in (u, v) using midpoints of arcs
    let mut area2 = 0.0;
    for &(k, _rev, s, e) in &oriented {
        match steps[k] {
            Step::Line(_, _) => {
                area2 += s[0] * e[1] - e[0] * s[1];
            }
            Step::Arc(c, r, a0, a1) => {
                let am = 0.5 * (a0 + a1);
                let mid = [c[0] + r * am.cos(), c[1] + r * am.sin()];
                area2 += s[0] * mid[1] - mid[0] * s[1];
                area2 += mid[0] * e[1] - e[0] * mid[1];
            }
        }
    }
    let flip_all = area2 < 0.0;
    if flip_all {
        oriented.reverse();
    }

    let mut edges: Vec<Edge> = Vec::with_capacity(m);
    for &(k, rev, _, _) in &oriented {
        let is_rev = rev ^ flip_all;
        let edge = match steps[k] {
            Step::Line(a, b) => {
                if is_rev {
                    MakeEdge::from_points(&at(b), &at(a))?.edge()?.clone()
                } else {
                    MakeEdge::from_points(&at(a), &at(b))?.edge()?.clone()
                }
            }
            Step::Arc(c, r, a0, a1) => {
                let ax2 = Ax2::new(at(c), dn, du)?;
                let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r * IN)?));
                let e = MakeEdge::curve_params(&circ, a0, a1)?.edge()?.clone();
                if is_rev {
                    e.reversed()
                } else {
                    e
                }
            }
        };
        edges.push(edge);
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(at([0.0, 0.0]), dn, du)?)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    Ok((face, n))
}

fn section_prism(
    o: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    steps: &[Step],
    depth_in: f64,
) -> Result<Shape, Refusal> {
    let (face, n) = section_face(o, u, v, steps)?;
    let d = depth_in * IN;
    extrude(face.as_shape(), Vec3::new(n[0] * d, n[1] * d, n[2] * d))
}

fn outline(corners: &[Corner]) -> Vec<Step> {
    let mut at = corners[0].0;
    let mut steps = Vec::with_capacity(corners.len());
    for (k, &(_, arc)) in corners.iter().enumerate() {
        let next = corners[(k + 1) % corners.len()].0;
        match arc {
            None => {
                steps.push(L(at, next));
                at = next;
            }
            Some((c, ccw)) => {
                let r = (at[0] - c[0]).hypot(at[1] - c[1]);
                let a = (at[1] - c[1]).atan2(at[0] - c[0]);
                let b = (next[1] - c[1]).atan2(next[0] - c[0]);
                let (a0, a1) = if ccw { (a, b) } else { (b, a) };
                let a1 = a0 + (a1 - a0).rem_euclid(TAU);
                steps.push(A(c, r, a0, a1));
                at = [c[0] + r * b.cos(), c[1] + r * b.sin()];
            }
        }
    }
    steps
}

fn turned() -> Result<Shape, Refusal> {
    let (r, t, h, c) = (FLANGE_RADIUS, FLANGE_TOP, HUB_RADIUS, HUB_CHAMFER);
    let (face, _) = section_face(
        [0.0; 3],
        Y,
        Z,
        &[
            L([0.0, 0.0], [r, 0.0]),
            L([r, 0.0], [r, t]),
            L([r, t], [h, t]),
            L([h, t], [h, HUB_TOP - c]),
            L([h, HUB_TOP - c], [h - c, HUB_TOP]),
            L([h - c, HUB_TOP], [0.0, HUB_TOP]),
            L([0.0, HUB_TOP], [0.0, 0.0]),
        ],
    )?;
    revolve(face.as_shape(), Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ), TAU)
}

fn bore() -> Result<Shape, Refusal> {
    let (r, c) = (BORE_RADIUS, BORE_CHAMFER);
    let (face, _) = section_face(
        [0.0; 3],
        X,
        Z,
        &[
            L([0.0, -0.1], [r + c + 0.1, -0.1]),
            L([r + c + 0.1, -0.1], [r, c]),
            L([r, c], [r, BORE_TOP]),
            L([r, BORE_TOP], [0.0, BORE_TOP]),
            L([0.0, BORE_TOP], [0.0, -0.1]),
        ],
    )?;
    revolve(face.as_shape(), Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ), TAU)
}

/// The bar across the flange: its top a flat between two strips of the crown.
fn bar() -> Result<Shape, Refusal> {
    let (w, c) = (BAR_HALF, [0.0, CROWN_AXIS]);
    let shoulder = (CROWN_RADIUS.powi(2) - w * w).sqrt() + CROWN_AXIS;
    let crease = (CROWN_RADIUS.powi(2) - (BAR_FLAT - CROWN_AXIS).powi(2)).sqrt();
    section_prism(
        [-BAR_REACH, 0.0, 0.0],
        Y,
        Z,
        &outline(&[
            ([-w, 0.5], None),
            ([w, 0.5], None),
            ([w, shoulder], Some((c, true))),
            ([crease, BAR_FLAT], None),
            ([-crease, BAR_FLAT], Some((c, true))),
            ([-w, shoulder], None),
        ]),
        2.0 * BAR_REACH,
    )
}

/// The flange, hub and bar with the roots between them rounded: around the hub on the flange and
/// over the bar's top, up the four corners of hub and bar, and along the bar's foot.
fn body() -> Result<Shape, Refusal> {
    let mut body = fuse(&turned()?, &bar()?)?;
    for x0 in [FLAT_X, -12.0] {
        let flat = box_corners(
            mm_pnt([x0, -12.0, -1.0]),
            mm_pnt([x0 + 12.0 - FLAT_X, 12.0, 3.0]),
        )?;
        body = cut(&body, &flat)?;
    }
    let near = |a: f64, b: f64| (a - b * IN).abs() < 1e-6;
    let roots = edges_where(&body, |p| {
        let on_flange = near(p.z(), FLANGE_TOP);
        // The hub's seam has its middle above the bar.
        let on_bar = p.z() > FLANGE_TOP * IN && p.z() < BAR_FLAT * IN + 1e-6;
        let on_hub = near(p.x().hypot(p.y()), HUB_RADIUS);
        on_hub && (on_flange || on_bar) || on_flange && near(p.y().abs(), BAR_HALF)
    });
    let body = fillet_edges(&body, &roots, ROUND * IN)?;
    cut(&body, &bore()?)
}

fn leaning_prism(y0: f64, front: bool, foot: f64, reach: f64) -> Result<Shape, Refusal> {
    let (s, c) = LEAN.to_radians().sin_cos();
    let f = ROUND;
    let side = |z: f64| y0 + (z - HUB_TOP) * s / c;
    let g = if front { -1.0 } else { 1.0 };
    let cy = y0 + g * f * (1.0 + g * s) / c;
    let touch = [cy - g * f * c, HUB_TOP + f + g * f * s];
    let far = if front { 4.0 } else { -5.0 };
    let lean = LEAN.to_radians();
    let (a0, a1) = if front {
        (-FRAC_PI_2, -lean)
    } else {
        (PI - lean, 1.5 * PI)
    };
    let x0 = if front { -4.2 } else { -4.5 };
    section_prism(
        [x0, 0.0, 0.0],
        Y,
        Z,
        &[
            L([cy, foot], [cy, HUB_TOP]),
            A([cy, HUB_TOP + f], f, a0, a1),
            L(touch, [side(reach), reach]),
            L([side(reach), reach], [far, reach]),
            L([far, reach], [far, foot]),
            L([far, foot], [cy, foot]),
        ],
        -2.0 * x0,
    )
}

fn sides_prism(x: f64, foot: f64) -> Result<Shape, Refusal> {
    let (f, t) = (ROUND, BLOCK_TOP);
    section_prism(
        [0.0, 5.2, 0.0],
        X,
        Z,
        &[
            L([-x - f, foot], [x + f, foot]),
            L([x + f, foot], [x + f, HUB_TOP]),
            A([x + f, HUB_TOP + f], f, PI, 1.5 * PI),
            L([x, HUB_TOP + f], [x, t]),
            L([x, t], [-x, t]),
            L([-x, t], [-x, HUB_TOP + f]),
            A([-x - f, HUB_TOP + f], f, -FRAC_PI_2, 0.0),
            L([-x - f, HUB_TOP], [-x - f, foot]),
        ],
        10.4,
    )
}

fn block_on_hub() -> Result<Shape, Refusal> {
    let (f, b) = (ROUND, BACK_RADIUS);
    let front = leaning_prism(FRONT_Y, true, BLOCK_FOOT, BLOCK_REACH)?;
    let backs = leaning_prism(
        FRONT_Y + WING / LEAN.to_radians().cos(),
        false,
        BLOCK_FOOT - 0.1,
        BLOCK_REACH + 0.1,
    )?;
    let ends = sides_prism(WING_X, BLOCK_FOOT - 0.2)?;
    let sides = sides_prism(MIDDLE_X, BLOCK_FOOT - 0.25)?;
    let (back_face, _) = section_face(
        [0.0, BACK_Y, 0.0],
        X,
        Z,
        &[
            L([0.0, BLOCK_FOOT - 0.3], [b + f, BLOCK_FOOT - 0.3]),
            L([b + f, BLOCK_FOOT - 0.3], [b + f, HUB_TOP]),
            A([b + f, HUB_TOP + f], f, PI, 1.5 * PI),
            L([b, HUB_TOP + f], [b, BLOCK_REACH + 0.2]),
            L([b, BLOCK_REACH + 0.2], [0.0, BLOCK_REACH + 0.2]),
            L([0.0, BLOCK_REACH + 0.2], [0.0, BLOCK_FOOT - 0.3]),
        ],
    )?;
    let back = revolve(
        back_face.as_shape(),
        Ax1::new(mm_pnt([0.0, BACK_Y, 0.0]), Dir::DZ),
        TAU,
    )?;
    let wings = common(&common(&front, &backs)?, &ends)?;
    let middle = common(&common(&front, &sides)?, &back)?;
    fuse(&wings, &middle)
}

fn shaft() -> Result<Shape, Refusal> {
    let (r, f, c, t, b) = (SHAFT_RADIUS, ROUND, SHAFT_CHAMFER, SHAFT_TOP, BLOCK_TOP);
    let (face, _) = section_face(
        [0.0; 3],
        X,
        Z,
        &[
            L([0.0, b - 0.1], [r + f, b - 0.1]),
            L([r + f, b - 0.1], [r + f, b]),
            A([r + f, b + f], f, PI, 1.5 * PI),
            L([r, b + f], [r, t - c]),
            L([r, t - c], [r - c, t]),
            L([r - c, t], [0.0, t]),
            L([0.0, t], [0.0, b - 0.1]),
        ],
    )?;
    revolve(face.as_shape(), Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ), TAU)
}

fn drill(at: [f64; 3], axis: [f64; 3], r: f64, top: f64, depth: f64) -> Result<Shape, Refusal> {
    let tip = depth - r / POINT.to_radians().tan();
    let across = if axis[2].abs() > 0.9 { X } else { Z };
    let (face, _) = section_face(
        at,
        axis,
        across,
        &[
            L([top, 0.0], [top, r]),
            L([top, r], [depth, r]),
            L([depth, r], [tip, 0.0]),
            L([tip, 0.0], [top, 0.0]),
        ],
    )?;
    revolve(face.as_shape(), Ax1::new(mm_pnt(at), dir(axis)?), TAU)
}

/// What is drilled, milled and engraved: the bolt holes with their counterbores, on each side the
/// slot, its holes and the block's cross holes, and the two glyphs.
fn cutters() -> Result<Vec<Shape>, Refusal> {
    let mut tools = Vec::new();
    for [x, y] in HOLES {
        let through = cylinder(
            Ax2::from_pnt_dir(mm_pnt([x, y, -0.1]), Dir::DZ),
            HOLE_RADIUS * IN,
            1.2 * IN,
        )?;
        tools.push(through);
        let cbore = cylinder(
            Ax2::from_pnt_dir(mm_pnt([x, y, COUNTERBORE_FLOOR]), Dir::DZ),
            COUNTERBORE_RADIUS * IN,
            0.6 * IN,
        )?;
        tools.push(cbore);
    }
    for s in [1.0, -1.0] {
        let (e, w, out) = (s * SLOT_END, SLOT_HALF, s * 11.0);
        let a0 = if s > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
        let round = A([e, 0.0], w, a0, a0 + PI);
        let slot = section_prism(
            [0.0, 0.0, SLOT_FLOOR],
            X,
            Y,
            &[
                L([e, -w], [out, -w]),
                L([out, -w], [out, w]),
                L([out, w], [e, w]),
                round,
            ],
            1.0,
        )?;
        tools.push(slot);
        for x in SLOT_HOLES {
            tools.push(drill(
                [s * x, 0.0, 0.0],
                Z,
                SLOT_HOLE_RADIUS,
                SLOT_FLOOR + 0.1,
                SLOT_HOLE_DEPTH,
            )?);
        }
        for [y, z] in CROSS {
            tools.push(drill(
                [0.0, y, z],
                [s, 0.0, 0.0],
                CROSS_RADIUS,
                WING_X + 0.1,
                CROSS_DEPTH,
            )?);
        }
    }
    for glyph in GLYPHS {
        tools.push(section_prism(
            [ENGRAVED_FLOOR, 0.0, 0.0],
            Y,
            Z,
            &outline(glyph),
            0.2,
        )?);
    }
    Ok(tools)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut part = body()?;
    part = fuse(&part, &block_on_hub()?)?;
    part = fuse(&part, &shaft()?)?;
    let mut op = Cut::new_multi(vec![part], cutters()?);
    op.build();
    if !op.is_done() {
        return Err(Refusal("BOP Cut not done".into()));
    }
    Ok(op.shape().clone())
}
