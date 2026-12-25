//! A dome machined in five axes by four cutters: roughed in level rings by a bull-nose mill,
//! finished along 180 meridians (latitude 3° to 75°, 2° apart), 15 circles near the pole
//! (latitude 75° to 89°) and a plunge at the pole by a ball-end mill held square to the dome,
//! then spot-faced and drilled at 12 points of latitude 40° square to the dome.
//!
//! Every cut is swept as a solid with `occt_solidsweep::sweep_solid` (except the five pole rings
//! at latitude 85°..=89° whose rotation axis OZ passes through the ball, which are exact full
//! revolutions of the cutter's x >= 0 meridian profile). Because the program has exact 12-fold
//! rotational symmetry (gcd(180, 12) = 12, 30° per sector) and every meridian pass's distance to
//! a point increases monotonically with angular separation from its meridian plane, only the
//! passes inside [0°, 30°] affect that sector. One 30° sector is machined and patterned 12 times.

use crate::helpers::rotate;
use crate::Refusal;
use occt_bop::bopalgo::{Bop, Operation};
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_brepbuilder2::modifier::Transform;
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax1, Ax2, Ax3, Dir, Pnt, Trsf, Vec3, D};
use occt_prim::prism::MakePrism;
use occt_prim::revol::MakeRevol;
use occt_solidsweep::{sweep_solid, Motion};
use occt_topo::{Edge, Shape};
use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};
use std::sync::Arc;

const BLANK_R: f64 = 50.0;
const BLANK_H: f64 = 45.0;
const DOME: f64 = 40.0;
const CLEAR: f64 = 90.0;
const NEAR: f64 = 70.0;

const BULL_R: f64 = 8.0;
const BULL_CORNER: f64 = 2.0;
const BULL_LEN: f64 = 40.0;

const BALL_R: f64 = 4.0;
const BALL_LEN: f64 = 40.0;

const FLAT_R: f64 = 5.0;
const FLAT_LEN: f64 = 40.0;
const SEAT_DEPTH: f64 = 38.5;

const DRILL_R: f64 = 2.5;
const DRILL_HALF_DEG: f64 = 45.0;
const DRILL_LEN: f64 = 40.0;
const HOLE_DEPTH: f64 = 30.0;

const N_MER: usize = 180;
const N_SEATS: usize = 12;

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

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
    Ok(MakeRevol::full(face.as_shape(), &gp::OZ, true)?
        .shape()
        .clone())
}

fn flat(radius: f64, length: f64) -> Result<Shape, Refusal> {
    meridian_solid(
        &[(0.0, 0.0), (radius, 0.0), (radius, length), (0.0, length)],
        &[],
    )
}

fn bull(radius: f64, corner: f64, length: f64) -> Result<Shape, Refusal> {
    let flat_end = radius - corner;
    let middle = (
        flat_end + corner * FRAC_1_SQRT_2,
        corner - corner * FRAC_1_SQRT_2,
    );
    meridian_solid(
        &[
            (0.0, 0.0),
            (flat_end, 0.0),
            (radius, corner),
            (radius, length),
            (0.0, length),
        ],
        &[(1, middle)],
    )
}

fn ball(radius: f64, length: f64) -> Result<Shape, Refusal> {
    let middle = (radius * FRAC_1_SQRT_2, radius - radius * FRAC_1_SQRT_2);
    meridian_solid(
        &[(0.0, 0.0), (radius, radius), (radius, length), (0.0, length)],
        &[(0, middle)],
    )
}

/// Ball-end mill whose non-cutting far shank end (above `length - radius`, well outside the
/// blank's max radius `hypot(50, 45) ≈ 67.3 < 76`) is rounded into a hemisphere so circular
/// orbits meet the cutter in a single interval and `sweep_solid` emits exact elementary walls.
fn ball_capsule(radius: f64, length: f64) -> Result<Shape, Refusal> {
    let m0 = (radius * FRAC_1_SQRT_2, radius - radius * FRAC_1_SQRT_2);
    let m1 = (
        radius * FRAC_1_SQRT_2,
        (length - radius) + radius * FRAC_1_SQRT_2,
    );
    meridian_solid(
        &[
            (0.0, 0.0),
            (radius, radius),
            (radius, length - radius),
            (0.0, length),
        ],
        &[(0, m0), (2, m1)],
    )
}

fn drill(radius: f64, half_deg: f64, length: f64) -> Result<Shape, Refusal> {
    let shoulder = radius / half_deg.to_radians().tan();
    meridian_solid(
        &[
            (0.0, 0.0),
            (radius, shoulder),
            (radius, length),
            (0.0, length),
        ],
        &[],
    )
}

fn normal(lat_deg: f64, lon_deg: f64) -> (f64, f64, f64) {
    let l = lat_deg.to_radians();
    let p = lon_deg.to_radians();
    (l.cos() * p.cos(), l.cos() * p.sin(), l.sin())
}

fn scaled(v: (f64, f64, f64), k: f64) -> (f64, f64, f64) {
    (k * v.0, k * v.1, k * v.2)
}

fn standing(tip: (f64, f64, f64), axis: (f64, f64, f64)) -> Result<Trsf, Refusal> {
    let a = Vec3::new(axis.0, axis.1, axis.2).normalized()?;
    let z = Vec3::new(0.0, 0.0, 1.0);
    let k = z.crossed(&a);
    let mut rot = Trsf::new();
    if k.magnitude() > 1e-15 {
        rot.set_rotation(&Ax1::new(gp::ORIGIN, Dir::from_vec(k)?), z.angle(&a)?);
    } else if a.z() < 0.0 {
        rot.set_rotation(&gp::OX, PI);
    }
    let mut shift = Trsf::new();
    shift.set_translation(&Vec3::new(tip.0, tip.1, tip.2));
    Ok(shift.multiplied(&rot))
}

fn place(shape: &Shape, tip: (f64, f64, f64), axis: (f64, f64, f64)) -> Result<Shape, Refusal> {
    let tr = standing(tip, axis)?;
    Ok(Transform::new(shape, &tr, true)?.shape()?.clone())
}

fn bop(op_kind: Operation, args: Vec<Shape>, tools: Vec<Shape>, tag: &str) -> Result<Shape, Refusal> {
    let mut op = Bop::new();
    op.set_operation(op_kind);
    op.set_arguments(args);
    op.set_tools(tools);
    op.set_non_destructive(true);
    op.set_run_parallel(true);
    op.perform();
    if op.has_errors() {
        return Err(format!("{tag} BOP failed: {:?}", op.report()).into());
    }
    Ok(op.shape().clone())
}

fn blank_sector(radius: f64, height: f64, dphi: f64) -> Result<Shape, Refusal> {
    let p0 = Pnt::new(0.0, 0.0, 0.0);
    let p1 = Pnt::new(radius, 0.0, 0.0);
    let pm = Pnt::new(radius * (0.5 * dphi).cos(), radius * (0.5 * dphi).sin(), 0.0);
    let p2 = Pnt::new(radius * dphi.cos(), radius * dphi.sin(), 0.0);
    let e0 = MakeEdge::from_points(&p0, &p1)?.edge()?.clone();
    let e1 = arc_edge(p1, pm, p2)?;
    let e2 = MakeEdge::from_points(&p2, &p0)?.edge()?.clone();
    let w = MakeWire::from_edges(&[e0, e1, e2])?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        p0,
        D::Z,
        D::X,
    ))));
    let f = MakeFace::surface_wire(&pl, &w, true)?
        .face_result()?
        .clone();
    Ok(MakePrism::new(f.as_shape(), &Vec3::new(0.0, 0.0, height), false, true)?.shape)
}

/// Exact full revolution of `bull(r, c, length)` at `(rr, 0, z)` about OZ (fallback if a roughing
/// arc would self-overlap).
fn rough_ring_full(rr: f64, z: f64, r: f64, c: f64, length: f64) -> Result<Shape, Refusal> {
    let f = r - c;
    let d = c * FRAC_1_SQRT_2;
    let m_out = (rr + f + d, z + c - d);
    let m_in = (rr - f - d, z + c - d);
    meridian_solid(
        &[
            (rr - f, z),
            (rr + f, z),
            (rr + r, z + c),
            (rr + r, z + length),
            (rr - r, z + length),
            (rr - r, z + c),
        ],
        &[(1, m_out), (5, m_in)],
    )
}

/// Exact full revolution of `ball_capsule(r, length)` tilted at `lat_deg` about OZ.
/// Used for pole rings (`lat = 85°..=89°`) where OZ passes through the ball: for `lat >= 75°`,
/// both radial extrema of the tilted capsule lie in its `y = 0` meridian plane, so revolving the
/// `x >= 0`-clipped `xz` cross-section gives the exact swept solid.
fn pole_ring_full(lat_deg: f64, r: f64, length: f64, dome: f64) -> Result<Shape, Refusal> {
    let l = lat_deg.to_radians();
    let (cl, sl) = (l.cos(), l.sin());
    let cx = (dome + r) * cl;
    let cz = (dome + r) * sl;
    let h = length - 2.0 * r;
    let tx = cx + h * cl;
    let tz = cz + h * sl;
    let ox0 = cx + r * sl;
    let oz0 = cz - r * cl;
    let ox1 = tx + r * sl;
    let oz1 = tz - r * cl;
    let ix0 = cx - r * sl;
    let iz0 = cz + r * cl;
    let ix1 = tx - r * sl;
    let iz1 = tz + r * cl;

    if cx > r + 1e-6 {
        let bot_mid = (cx - r * cl, cz - r * sl);
        let top_mid = (tx + r * cl, tz + r * sl);
        meridian_solid(
            &[(ix0, iz0), (ox0, oz0), (ox1, oz1), (ix1, iz1)],
            &[(0, bot_mid), (2, top_mid)],
        )
    } else {
        let z_bot = cz - (r * r - cx * cx).max(0.0).sqrt();
        let a0 = (z_bot - cz).atan2(-cx);
        let a1 = (oz0 - cz).atan2(ox0 - cx);
        let mut da = a1 - a0;
        if da <= 0.0 {
            da += TAU;
        }
        let amid = a0 + 0.5 * da;
        let mid_bot = (cx + r * amid.cos(), cz + r * amid.sin());

        if ix1 > 0.0 {
            let s_cross = (r * sl - cx) / cl;
            let z_top = iz0 + s_cross * sl;
            let top_mid = (tx + r * cl, tz + r * sl);
            meridian_solid(
                &[
                    (0.0, z_bot),
                    (ox0, oz0),
                    (ox1, oz1),
                    (ix1, iz1),
                    (0.0, z_top),
                ],
                &[(0, mid_bot), (2, top_mid)],
            )
        } else {
            let z_top = tz + (r * r - tx * tx).max(0.0).sqrt();
            let b0 = (oz1 - tz).atan2(ox1 - tx);
            let b1 = (z_top - tz).atan2(-tx);
            let mut db = b1 - b0;
            if db <= 0.0 {
                db += TAU;
            }
            let bmid = b0 + 0.5 * db;
            let mid_top = (tx + r * bmid.cos(), tz + r * bmid.sin());
            meridian_solid(
                &[(0.0, z_bot), (ox0, oz0), (ox1, oz1), (0.0, z_top)],
                &[(0, mid_bot), (2, mid_top)],
            )
        }
    }
}

pub fn build() -> Result<Shape, Refusal> {
    let n_sec = gcd(N_MER, N_SEATS);
    let dphi = TAU / n_sec as f64;
    let mut sector = blank_sector(BLANK_R, BLANK_H, dphi)?;

    // 1. Roughing: 18 level circles swept with the bull-nose mill over arcs padded past [0, dphi]
    // so the start and end copies lie outside the sector.
    let rough_tool = bull(BULL_R, BULL_CORNER, BULL_LEN)?;
    for &z in &[41.0, 36.0, 31.0, 26.0, 21.0, 16.0, 11.0, 6.0] {
        let rho = (DOME * DOME - z * z).max(0.0).sqrt();
        let mut radii = Vec::new();
        let mut r = rho + 9.0;
        while r < 58.0 {
            radii.push(r);
            r += 12.0;
        }
        for &r in radii.iter().rev() {
            let ring = if r > BULL_R + 1e-3 {
                let half_ang = (BULL_R / r).asin();
                let pad = half_ang + 0.05;
                let span = dphi + 2.0 * pad;
                if span < TAU - 2.0 * half_ang - 0.1 {
                    let start = -pad;
                    let placed = place(
                        &rough_tool,
                        (r * start.cos(), r * start.sin(), z),
                        (0.0, 0.0, 1.0),
                    )?;
                    sweep_solid(&placed, &Motion::turn(gp::OZ), 0.0, span)?
                } else {
                    rough_ring_full(r, z, BULL_R, BULL_CORNER, BULL_LEN)?
                }
            } else {
                rough_ring_full(r, z, BULL_R, BULL_CORNER, BULL_LEN)?
            };
            sector = bop(Operation::Cut, vec![sector], vec![ring], "roughing")?;
        }
    }

    // 2. Finishing near the pole: rings lat = 89°..=76° and the pole plunge.
    let finish_cap = ball_capsule(BALL_R, BALL_LEN)?;
    for lat in (76..90).rev() {
        let lat_f = lat as f64;
        let cx = (DOME + BALL_R) * lat_f.to_radians().cos();
        let ring = if cx > BALL_R + 1e-3 {
            let half_ang = (BALL_R / cx).asin();
            let pad = half_ang + 0.05;
            let span = dphi + 2.0 * pad;
            if span < TAU - 2.0 * half_ang - 0.1 {
                let n0 = normal(lat_f, (-pad).to_degrees());
                let placed = place(&finish_cap, scaled(n0, DOME), n0)?;
                sweep_solid(&placed, &Motion::turn(gp::OZ), 0.0, span)?
            } else {
                pole_ring_full(lat_f, BALL_R, BALL_LEN, DOME)?
            }
        } else {
            pole_ring_full(lat_f, BALL_R, BALL_LEN, DOME)?
        };
        sector = bop(Operation::Cut, vec![sector], vec![ring], "pole ring")?;
    }
    let pole_tool = place(&ball(BALL_R, BALL_LEN)?, (0.0, 0.0, CLEAR), (0.0, 0.0, 1.0))?;
    let pole_plunge = sweep_solid(
        &pole_tool,
        &Motion::slide(Vec3::new(0.0, 0.0, -(CLEAR - DOME))),
        0.0,
        1.0,
    )?;
    sector = bop(Operation::Cut, vec![sector], vec![pole_plunge], "pole plunge")?;

    // 2b. Finishing along the meridians inside [0, dphi]: one meridian swept by turning 72° about
    // the level line (0, -1, 0), rotated to each longitude in the sector.
    let n_mer_start = normal(3.0, 0.0);
    let mer_tool = place(&finish_cap, scaled(n_mer_start, DOME), n_mer_start)?;
    let mer_axis = Ax1::new(gp::ORIGIN, Dir::new(0.0, -1.0, 0.0)?);
    let one_mer = sweep_solid(&mer_tool, &Motion::turn(mer_axis), 0.0, 72.0_f64.to_radians())?;
    let mer_per_sec = N_MER / n_sec;
    let mer_step = TAU / N_MER as f64;
    for k in 0..=mer_per_sec {
        let pass = if k == 0 {
            one_mer.clone()
        } else {
            rotate(&one_mer, gp::OZ, k as f64 * mer_step)?
        };
        sector = bop(Operation::Cut, vec![sector], vec![pass], "meridian")?;
    }

    // 2c. Finishing ring at lat = 75°, cut after the meridians over an arc whose end caps lie
    // well outside [0, dphi].
    let cx75 = (DOME + BALL_R) * 75.0_f64.to_radians().cos();
    let pad75 = (BALL_R / cx75).asin() + 0.08;
    let n75 = normal(75.0, (-pad75).to_degrees());
    let tool75 = place(&finish_cap, scaled(n75, DOME), n75)?;
    let arc75 = sweep_solid(&tool75, &Motion::turn(gp::OZ), 0.0, dphi + 2.0 * pad75)?;
    sector = bop(Operation::Cut, vec![sector], vec![arc75], "pole ring 75")?;

    // 3 & 4. Spot face and drill at latitude 40° inside this sector.
    let seat_step = TAU / N_SEATS as f64;
    let seats_per_sec = N_SEATS / n_sec;
    let flat_tool = flat(FLAT_R, FLAT_LEN)?;
    let drill_tool = drill(DRILL_R, DRILL_HALF_DEG, DRILL_LEN)?;
    let mut holes = Vec::with_capacity(2 * seats_per_sec);
    for k in 0..seats_per_sec {
        let lon_deg = ((k as f64 + 0.5) * seat_step).to_degrees();
        let n = normal(40.0, lon_deg);
        let spot = sweep_solid(
            &place(&flat_tool, scaled(n, NEAR), n)?,
            &Motion::slide(Vec3::new(
                (SEAT_DEPTH - NEAR) * n.0,
                (SEAT_DEPTH - NEAR) * n.1,
                (SEAT_DEPTH - NEAR) * n.2,
            )),
            0.0,
            1.0,
        )?;
        let hole = sweep_solid(
            &place(&drill_tool, scaled(n, NEAR), n)?,
            &Motion::slide(Vec3::new(
                (HOLE_DEPTH - NEAR) * n.0,
                (HOLE_DEPTH - NEAR) * n.1,
                (HOLE_DEPTH - NEAR) * n.2,
            )),
            0.0,
            1.0,
        )?;
        holes.push(spot);
        holes.push(hole);
    }
    sector = bop(Operation::Cut, vec![sector], holes, "spot and drill")?;

    // Pattern the machined sector around OZ and fuse into one solid.
    let mut copies = Vec::with_capacity(n_sec - 1);
    for s in 1..n_sec {
        copies.push(rotate(&sector, gp::OZ, s as f64 * dphi)?);
    }
    bop(Operation::Fuse, vec![sector], copies, "sector pattern")
}
