//! #3DBenchy, the original from its designer's CAD file (1385 faces), built stage by stage from
//! numbers measured on the reference (its nets, planes, radii and font outlines; nothing is read
//! at run time).
//!
//! The hull's side is the reference's own 12 × 6 bicubic net, the other side its mirror image; the
//! transom is ruled across between the two nets' first rows (it lies on the extrusion of their
//! profile across the boat, as the reference's does); the keel z = 0 and the plane z = 30 close
//! it, and the stem and the transom's two corners are rounded to 2.
//!
//! The gunwale is a side view (its top and its bottom, each an arc, a ramp and the bow deck's
//! slope) within its walls: those of the stern and the sides upright, those of the bow square to
//! the bow deck. Its rims are rounded to 0.2, each set of walls by itself, and it is fused to the
//! hull with a round of 0.2 in the hollow between them.
//!
//! The well is what lies over its floor (level, up a ramp, over a round to the bow deck), between
//! its two side walls (another net, 16 × 8, and its mirror image) and forward of its stern wall (a
//! spline in the side view). Each wall's foot is rounded to 1 by itself, so the rounds meet in
//! mitres. Cut out of the boat, its rim is rounded to 0.2, then its three corners to 0.6, from the
//! sheer down the mitres to where they run out on the floor.
//!
//! The wheelhouse and the cargo box (`benchy/house.rs`) are built from their walls' planes,
//! hollowed, and fused to the boat once their rooms are cut out of its deck. The small parts
//! (`benchy/parts.rs`) add the tapered chimney, dashboard steering wheel, stern drain, stern rod
//! holder with its rounds and bore, and bow hawsepipes with their proud bosses. The three
//! lettering groups add the keel's recessed `CT3D.xyz` (`benchy/bottom.rs`), the transom's raised
//! `#3DBenchy` nameplate (`benchy/stern.rs`), and the recessed text inside the wheelhouse's back
//! wall (`benchy/back_text.rs`).

#[path = "benchy/back_text.rs"]
mod back_text;
#[path = "benchy/bottom.rs"]
mod bottom;
#[path = "benchy/house.rs"]
mod house;
#[path = "benchy/parts.rs"]
mod parts;
#[path = "benchy/stern.rs"]
mod stern;

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BSplineCurve, BSplineSurface, Circle, Curve, GeomCurve, GeomSurface, HSurface, Plane, Surface};
use occt_geom::geom2d::GeomCurve2d;
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{top_exp, Edge, Face, IndexedDataMapOfShapeListOfShape, Orientation, Shape, ShapeEnum, Shell};
use occt_topo::brep::tool as bt;
use std::sync::Arc;

/// The hull's side (y ≥ 0), its net from the stern (row 0, on the transom) to the stem (row 11,
/// on y = 0), each row from the keel (z = 0) to z = 30.
const HULL_U_KNOTS: [f64; 6] = [0.0, 0.505209458052, 0.628907093539, 0.752604729026, 0.876302364513, 1.0];
const HULL_U_MULTS: [i32; 6] = [4, 2, 2, 2, 2, 4];
const HULL_V_KNOTS: [f64; 4] = [0.0, 0.33885526461, 0.669860758304, 1.0];
const HULL_V_MULTS: [i32; 4] = [4, 1, 1, 4];
#[rustfmt::skip]
const HULL: [[[f64; 3]; 6]; 12] = [
    [[-25.0, 6.5, 0.0], [-26.57777641107, 8.197438248923, 3.312625466187], [-29.69677916398, 11.552992644415, 9.861137584807], [-30.07483415706, 13.106842064359, 19.999488379495], [-30.02492292061, 13.702540855695, 26.66940917105], [-30.0, 14.0, 30.0]],
    [[-16.66666666666, 7.0, 0.0], [-18.03251665944, 8.916665306792, 3.312625466187], [-20.73257596925, 12.705595301137, 9.861137584807], [-19.33270927174, 13.986518410637, 19.999488379495], [-19.33312549458, 14.217829382665, 26.66940917105], [-19.33333333333, 14.333333333333, 30.0]],
    [[-6.950266645925, 7.582984001244, 0.0], [-9.028008918929, 9.645177098624, 3.312625466187], [-13.13536140806, 13.72179144183, 9.861137584807], [-9.055980196929, 14.830199028392, 19.999488379495], [-9.101250226588, 14.711600887823, 26.66940917105], [-9.12385558433, 14.65237951299, 30.0]],
    [[1.701732888017, 8.102103973281, 0.0], [1.037816403591, 10.528944724887, 3.312625466187], [-0.274636570159, 15.326407110558, 9.861137584807], [4.895637600882, 15.970068153998, 19.999488379495], [4.780903877591, 15.379840193519, 26.66940917105], [4.723612179757, 15.085112880617, 30.0]],
    [[3.273909940321, 7.905665073661, 0.0], [3.005333534887, 10.396804011904, 3.312625466187], [2.474402446022, 15.32137326755, 9.861137584807], [7.734465152984, 15.808947619794, 19.999488379495], [7.589591838546, 15.160334796254, 26.66940917105], [7.517250090045, 14.836453300636, 30.0]],
    [[6.123037754294, 7.141575383754, 0.0], [6.775069788777, 9.591344777798, 3.312625466187], [8.064029172544, 14.434133293574, 9.861137584807], [13.322295340781, 14.6502538104, 19.999488379495], [13.123645774595, 13.963963727869, 26.66940917105], [13.024451129862, 13.621268285702, 30.0]],
    [[7.403741324866, 6.573369612409, 0.0], [8.578258278967, 8.917268224239, 3.312625466187], [10.900083847829, 13.550767731218, 9.861137584807], [16.069440817466, 13.652245095007, 19.999488379495], [15.847519343976, 12.986819428067, 26.66940917105], [15.736703991372, 12.654542525098, 30.0]],
    [[9.710346372911, 5.165662246623, 0.0], [11.903177428421, 7.092650397247, 3.312625466187], [16.238041386833, 10.901986944831, 9.861137584807], [21.178857394431, 10.875037432489, 19.999488379495], [20.959823791916, 10.320291875967, 26.66940917105], [20.850450482911, 10.04328251998, 30.0]],
    [[10.738472722085, 4.324823380427, 0.0], [13.424884457139, 5.941695810174, 3.312625466187], [18.73547570332, 9.137984919383, 9.861137584807], [23.539190730541, 9.096487915529, 19.999488379495], [23.346744374626, 8.631417095415, 26.66940917105], [23.25064727121, 8.399186360344, 30.0]],
    [[12.558866662152, 2.375890240316, 0.0], [16.079465348804, 3.243217820806, 3.312625466187], [23.03910609288, 4.957780855363, 9.861137584807], [27.626071261995, 4.934550766355, 19.999488379495], [27.569636518995, 4.685909008561, 26.66940917105], [27.541456118756, 4.561751018671, 30.0]],
    [[13.352594697117, 1.266415636341, 0.0], [17.212347354189, 1.695881260029, 3.312625466187], [24.842439348502, 2.544863697061, 9.861137584807], [29.351305727852, 2.552712851944, 19.999488379495], [29.404550297108, 2.430426490871, 26.66940917105], [29.431137700407, 2.369363421995, 30.0]],
    [[14.0, 0.0, 0.0], [18.103159685683, 0.0, 3.312625466187], [26.214427077844, 0.0, 9.861137584807], [30.683994298373, 0.0, 19.999488379495], [30.894756815284, 0.0, 26.66940917105], [31.0, 0.0, 30.0]],
];
/// The radius of the stem's round and the transom's corners'.
const HULL_ROUND: f64 = 2.0;

fn pnt(p: [f64; 3]) -> Pnt {
    Pnt::new(p[0], p[1], p[2])
}

/// A face on the whole of `s`.
fn natural(s: &BSplineSurface) -> Result<Shape, Refusal> {
    let hs: HSurface = Arc::new(Surface::BSpline(s.clone()));
    Ok(MakeFace::surface(&hs, 1e-7)?.face_result()?.as_shape().clone())
}

/// The face of the plane z = `z` within the edges on `curves`.
fn level_cap(z: f64, curves: &[Curve]) -> Result<Shape, Refusal> {
    let mut edges = Vec::with_capacity(curves.len());
    for c in curves {
        edges.push(MakeEdge::curve(&Arc::new(c.clone()))?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::new(Pnt::new(0.0, 0.0, z), Dir::DZ, Dir::DX)?)));
    Ok(MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.as_shape().clone())
}

/// The closed solid of `faces`, sewn.
fn sewn_solid(faces: &[Shape]) -> Result<Shape, Refusal> {
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for f in faces {
        sewing.add(f)?;
    }
    sewing.perform()?;
    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err(Refusal("sewing gave no shell".into()));
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

/// One side of the hull (`sign` = 1 port, -1 starboard), its 12 × 6 bicubic net.
pub(super) fn hull_side(sign: f64) -> Result<BSplineSurface, Refusal> {
    let poles: Vec<Pnt> = HULL.iter().flatten().map(|p| pnt([p[0], sign * p[1], p[2]])).collect();
    Ok(BSplineSurface::new(&poles, 6, &HULL_U_KNOTS, &HULL_V_KNOTS, &HULL_U_MULTS, &HULL_V_MULTS, 3, 3, false, false)?)
}

/// The transom surface: each ruling across the boat at one point of the rows' common profile.
pub(super) fn transom_surface() -> Result<BSplineSurface, Refusal> {
    let poles: Vec<Pnt> = HULL[0].iter().flat_map(|p| [pnt(*p), pnt([p[0], -p[1], p[2]])]).collect();
    Ok(BSplineSurface::new(&poles, 2, &HULL_V_KNOTS, &[0.0, 1.0], &HULL_V_MULTS, &[2, 2], 3, 1, false, false)?)
}

/// The hull up to z = 30: both sides, the transom, the keel and the top, the stem and the
/// transom's corners rounded.
fn hull() -> Result<Shape, Refusal> {
    let (port, starboard) = (hull_side(1.0)?, hull_side(-1.0)?);
    let transom = transom_surface()?;
    let keel = level_cap(0.0, &[port.v_iso(0.0)?, starboard.v_iso(0.0)?, transom.u_iso(0.0)?])?;
    let top = level_cap(30.0, &[port.v_iso(1.0)?, starboard.v_iso(1.0)?, transom.u_iso(1.0)?])?;
    let solid = sewn_solid(&[natural(&port)?, natural(&starboard)?, natural(&transom)?, keel, top])?;

    let stem = edge_with_midpoint(&solid, |p| p.y().abs() < 1e-6 && p.x() > 20.0)?;
    let corner = |s: f64| edge_with_midpoint(&solid, move |p| p.x() < -24.0 && p.y() * s > 5.0 && p.z() > 1.0 && p.z() < 29.0);
    fillet_edges(&solid, &[stem, corner(1.0)?, corner(-1.0)?], HULL_ROUND)
}
/// One step of a sketch from the point before it.
enum Seg<'a> {
    Line(f64, f64),
    /// about (cx, cy) to (x, y), the way round that is under half a turn
    Arc(f64, f64, f64, f64),
    /// the cubic of these poles, clamped, each inner knot as often as it is listed
    Spline(&'a [[f64; 2]], &'a [f64]),
}
use Seg::{Arc as Turn, Line, Spline};

/// The face within a closed sketch on the plane of `ax` (x and y in its frame).
fn sketch(ax: &Ax2, from: [f64; 2], segs: &[Seg]) -> Result<Shape, Refusal> {
    let (o, u, v) = (ax.location(), ax.x_direction(), ax.y_direction());
    let at = |x: f64, y: f64| {
        Pnt::new(o.x() + x * u.x() + y * v.x(), o.y() + x * u.y() + y * v.y(), o.z() + x * u.z() + y * v.z())
    };
    let mut p = from;
    let mut edges = Vec::with_capacity(segs.len());
    for s in segs {
        let q = match *s {
            Line(x, y) => {
                edges.push(MakeEdge::from_points(&at(p[0], p[1]), &at(x, y))?.edge()?.clone());
                [x, y]
            }
            Turn(cx, cy, x, y) => {
                let (d0, d1) = ([p[0] - cx, p[1] - cy], [x - cx, y - cy]);
                let n = if d0[0] * d1[1] - d0[1] * d1[0] > 0.0 { *ax.direction() } else { ax.direction().reversed() };
                let c = Circle::new(Ax2::new(at(cx, cy), n, *u)?, d0[0].hypot(d0[1]))?;
                edges.push(MakeEdge::curve_points(&Arc::new(Curve::Circle(c)), &at(p[0], p[1]), &at(x, y))?.edge()?.clone());
                [x, y]
            }
            Spline(poles, inner) => {
                let pts: Vec<Pnt> = poles.iter().map(|q| at(q[0], q[1])).collect();
                let (mut knots, mut mults) = (vec![0.0], vec![4]);
                for &k in inner {
                    if k == knots[knots.len() - 1] {
                        mults[knots.len() - 1] += 1;
                    } else {
                        knots.push(k);
                        mults.push(1);
                    }
                }
                knots.push(1.0);
                mults.push(4);
                let c = BSplineCurve::new(pts, knots, mults, 3, false)?;
                edges.push(MakeEdge::curve(&Arc::new(Curve::BSpline(c)))?.edge()?.clone());
                poles[poles.len() - 1]
            }
        };
        p = q;
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(ax))));
    Ok(MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.as_shape().clone())
}

/// The boat's side view: x to the right, z up, seen from starboard (its normal is -y).
fn side_view(y: f64) -> Result<Ax2, Refusal> {
    Ok(Ax2::new(Pnt::new(0.0, y, 0.0), Dir::new(0.0, -1.0, 0.0)?, Dir::DX)?)
}
/// The bow deck's normal, pointing down and forward; the bow's frame is (across it, y) with
/// `BOW_ALONG` its first axis.
const BOW: [f64; 3] = [0.287206886, 0.0, -0.957868574];
const BOW_ALONG: [f64; 3] = [0.957868574, 0.0, 0.287206886];
/// The gunwale's top and bottom in the side view, stern to bow: each the sheer (an arc), a
/// round, the ramp up to the bow, a round and the bow deck.
const SHEER: [f64; 2] = [-23.0812226811, 113.724804662];
/// The band's rounds.
const RIM: f64 = 0.2;
/// The gunwale's plan at the bow, square to the bow deck: from the arc of 79.2 at each side to
/// the round of the tip.
const BOW_KNOTS: [f64; 9] = [0.015, 0.03, 0.05, 0.15, 0.35, 0.55, 0.75, 0.88, 0.96];
#[rustfmt::skip]
const BOW_PORT: [[f64; 2]; 13] = [
    [15.6, 15.268189436], [15.727278502, 15.248573152], [15.982572094, 15.212187209], [16.399802466, 15.109333706],
    [17.526770856, 14.83687237], [20.167234927, 14.068588632], [24.137901398, 12.400683843], [28.538905697, 9.692362242],
    [32.025984409, 6.747595877], [34.416765588, 4.156881377], [35.750443344, 2.473465607], [36.349773344, 1.634784707],
    [36.547886493, 1.354256833],
];
#[rustfmt::skip]
const BOW_STARBOARD: [[f64; 2]; 13] = [
    [15.6, 15.259398828], [15.727745557, 15.243375471], [15.984347561, 15.21574574], [16.400955916, 15.108906985],
    [17.527890181, 14.836618051], [20.168189381, 14.068207843], [24.13862163, 12.40031414], [28.539353636, 9.692013322],
    [32.026227068, 6.747359413], [34.416873894, 4.156746763], [35.750482672, 2.473413747], [36.34978341, 1.634770455],
    [36.547886493, 1.354256833],
];

/// A point `r` from `c` towards `to`.
fn towards(c: [f64; 2], to: [f64; 2], r: f64) -> [f64; 2] {
    let l = (to[0] - c[0]).hypot(to[1] - c[1]);
    [c[0] + r * (to[0] - c[0]) / l, c[1] + r * (to[1] - c[1]) / l]
}

/// The gunwale's side view, extruded across the boat.
fn gunwale_side() -> Result<Shape, Refusal> {
    // the ramp's normal (up and aft) in the side view, and the bow deck's (up and aft)
    let (ramp, deck) = ([-0.8167244002, 0.5770279490], [-BOW[0], -BOW[2]]);
    let off = |c: [f64; 2], n: [f64; 2], r: f64| [c[0] + r * n[0], c[1] + r * n[1]];
    // where the bow deck, `h` along its normal, passes x = 34
    let bow_end = |h: f64| [34.0, (h - BOW[0] * 34.0) / BOW[2]];
    // both runs: the sheer's radius, the round into the ramp and its radius, the round out of it
    let (t1, t2) = ([3.6316713859, 16.2362415187], [10.7972146041, 19.4462662495]);
    let (b1, b2) = ([4.0588980561, 15.627824622], [11.5384041417, 18.4157227197]);
    let (rt, rb) = (103.082138151, 104.782138151);
    let stern = |r: f64| [-32.0, SHEER[1] - (r * r - (-32.0f64 - SHEER[0]).powi(2)).sqrt()];
    let far = |c: [f64; 2], r: f64| towards(SHEER, c, r);
    let (s_t, s_b, e_t, e_b) = (stern(rt), stern(rb), bow_end(-17.525932938), bow_end(-15.825932938));
    let (p1, p2, p3, p4) = (far(t1, rt), off(t1, ramp, -2.0), off(t2, ramp, 2.0), off(t2, deck, 2.0));
    let (q1, q2, q3, q4) = (far(b1, rb), off(b1, ramp, -3.0), off(b2, ramp, 1.5), off(b2, deck, 1.5));
    let f = sketch(
        &side_view(20.0)?,
        s_b,
        &[
            Turn(SHEER[0], SHEER[1], q1[0], q1[1]),
            Turn(b1[0], b1[1], q2[0], q2[1]),
            Line(q3[0], q3[1]),
            Turn(b2[0], b2[1], q4[0], q4[1]),
            Line(e_b[0], e_b[1]),
            Line(e_t[0], e_t[1]),
            Line(p4[0], p4[1]),
            Turn(t2[0], t2[1], p3[0], p3[1]),
            Line(p2[0], p2[1]),
            Turn(t1[0], t1[1], p1[0], p1[1]),
            Turn(SHEER[0], SHEER[1], s_t[0], s_t[1]),
            Line(s_b[0], s_b[1]),
        ],
    )?;
    extrude(&f, Vec3::new(0.0, -40.0, 0.0))
}

/// The gunwale's walls that stand upright, as a prism: the stern, its corners and the long arcs
/// of the sides, run on past the bow.
fn upright_walls() -> Result<Shape, Refusal> {
    let (xs, yc) = (-29.176499, 9.1204334591);
    let (c, a, b) = ([-27.056499, yc], [-57.9494237, 330.686828], [6.26856057, -25.5125426]);
    let (p1, p2) = (towards(a, c, 320.926929864), towards(a, b, 320.926929864));
    let end = [33.0, b[1] + (41.0149730943f64.powi(2) - (33.0 - b[0]).powi(2)).sqrt()];
    let f = sketch(
        &Ax2::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ, Dir::DX)?,
        [xs, -yc],
        &[
            Turn(c[0], -c[1], p1[0], -p1[1]),
            Turn(a[0], -a[1], p2[0], -p2[1]),
            Turn(b[0], -b[1], end[0], -end[1]),
            Line(end[0], end[1]),
            Turn(b[0], b[1], p2[0], p2[1]),
            Turn(a[0], a[1], p1[0], p1[1]),
            Turn(c[0], c[1], xs, yc),
            Line(xs, -yc),
        ],
    )?;
    extrude(&f, Vec3::new(0.0, 0.0, 40.0))
}

/// The gunwale's walls square to the bow deck: the bow's two sides and its tip, run back past
/// the stern.
fn bow_walls() -> Result<Shape, Refusal> {
    let frame = Ax2::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(BOW[0], BOW[1], BOW[2])?, Dir::new(BOW_ALONG[0], BOW_ALONG[1], BOW_ALONG[2])?)?;
    // the frame's second axis is n x along: -y
    let port = BOW_PORT.map(|p| [p[0], -p[1]]);
    let mut starboard = BOW_STARBOARD;
    starboard.reverse();
    let back: Vec<f64> = BOW_KNOTS.iter().rev().map(|k| 1.0 - k).collect();
    let (cp, cs) = ([3.5360586194, 63.0076134555], [5.7430381934, -63.3248254408]);
    let (yp, ys) = (cp[1] - 79.2, cs[1] + 79.2);
    let f = sketch(
        &frame,
        [-45.0, yp],
        &[
            Line(cp[0], yp),
            Turn(cp[0], cp[1], port[0][0], port[0][1]),
            Spline(&port, &BOW_KNOTS),
            Turn(34.6302611667, 0.0, starboard[0][0], starboard[0][1]),
            Spline(&starboard, &back),
            Turn(cs[0], cs[1], cs[0], ys),
            Line(-45.0, ys),
            Line(-45.0, yp),
        ],
    )?;
    let up = |h: f64| Vec3::new(h * BOW[0], h * BOW[1], h * BOW[2]);
    translate(&extrude(&f, up(50.0))?, -40.0 * BOW[0], 0.0, -40.0 * BOW[2])
}

/// The gunwale, solid across the boat: its side view within its upright walls and within its bow
/// walls, each rounded by itself along the top and the bottom, so that the rounds meet in a
/// mitre where the two walls cross.
fn gunwale() -> Result<Shape, Refusal> {
    let side = gunwale_side()?;
    let upright = common(&side, &upright_walls()?)?;
    let bow = common(&side, &bow_walls()?)?;
    let upright = fillet_edges(&upright, &rim(&upright, Dir::DZ, |p| p.x() < 32.9)?, RIM)?;
    let down = Dir::new(BOW[0], BOW[1], BOW[2])?;
    let bow = fillet_edges(&bow, &rim(&bow, down, |p| p.x() > -31.9)?, RIM)?;
    common(&upright, &bow)
}

/// The edges where a wall along `axis` meets a face that is not one, among those whose midpoint
/// `keep` takes.
fn rim(solid: &Shape, axis: Dir, keep: impl Fn(&Pnt) -> bool) -> Result<Vec<Edge>, Refusal> {
    let mut of = IndexedDataMapOfShapeListOfShape::new();
    top_exp::map_shapes_and_ancestors(solid, ShapeEnum::Edge, ShapeEnum::Face, &mut of);
    let wall = |f: &Shape| -> Result<bool, Refusal> {
        let f = Face::from_shape_unchecked(f.clone());
        let (Some(surface), at) = bt::surface(&f) else { return Err("a face without a surface".into()) };
        let (u1, u2, v1, v2) = occt_shapeanalysis::shape_analysis::get_face_uv_bounds(&f);
        let d = surface.d1((u1 + u2) / 2.0, (v1 + v2) / 2.0)?;
        let n = d.d1u.crossed(&d.d1v).transformed(at.transformation());
        Ok((n.x() * axis.x() + n.y() * axis.y() + n.z() * axis.z()).abs() < 1e-9 * n.magnitude())
    };
    let mut out = Vec::new();
    for i in 1..=of.extent() {
        let e = Edge::from_shape_unchecked(of.find_key(i).clone());
        let faces: Vec<Shape> = of.find_from_index(i).to_vec();
        if faces.len() == 2 && wall(&faces[0])? != wall(&faces[1])? && edge_midpoint(&e).is_some_and(|p| keep(&p)) {
            out.push(e);
        }
    }
    Ok(out)
}

/// The edges where the solid's two faces meet at an angle, hollow (a root) or not, among those
/// whose midpoint `keep` takes.
fn creases(solid: &Shape, hollow: bool, keep: impl Fn(&Pnt) -> bool) -> Result<Vec<Edge>, Refusal> {
    let mut of = IndexedDataMapOfShapeListOfShape::new();
    top_exp::map_shapes_and_ancestors(solid, ShapeEnum::Edge, ShapeEnum::Face, &mut of);
    let mut out = Vec::new();
    for i in 1..=of.extent() {
        let e = Edge::from_shape_unchecked(of.find_key(i).clone());
        let faces: Vec<Face> = of.find_from_index(i).iter().map(|f| Face::from_shape_unchecked(f.clone())).collect();
        if faces.len() != 2 || bt::degenerated(&e) || !edge_midpoint(&e).is_some_and(|p| keep(&p)) {
            continue;
        }
        let (Some(c), a, b) = bt::curve_transformed(&e)? else { continue };
        let t = (a + b) / 2.0;
        let mut normals = Vec::new();
        for f in &faces {
            let (Some(pc), ..) = bt::curve_on_surface(&e, f) else { return Err("an edge without a curve on its face".into()) };
            let (Some(surface), uv) = (bt::surface_transformed(f)?, pc.value(t)?) else { return Err("a face without a surface".into()) };
            let d = surface.d1(uv.x(), uv.y())?;
            let n = d.d1u.crossed(&d.d1v).normalized()?;
            normals.push(if f.orientation() == Orientation::Reversed { n.multiplied(-1.0) } else { n });
        }
        let along = c.d1(t)?.d1.normalized()?;
        // the edge as the first face runs along it, that face on its left
        let in_first = Explorer::new(faces[0].as_shape(), ShapeEnum::Edge, ShapeEnum::Shape).find(|x| x.is_same(e.as_shape()));
        let backwards = in_first.is_some_and(|x| x.orientation() == Orientation::Reversed);
        let turn = normals[0].crossed(&normals[1]).dot(&along) * if backwards { -1.0 } else { 1.0 };
        if turn.abs() > 1e-3 && (turn < 0.0) == hollow {
            out.push(e);
        }
    }
    Ok(out)
}

/// The hull up to a level inside the gunwale, half way between its bottom and its top: the arc of
/// the sheer, the ramp and the bow deck.
fn hull_below_gunwale() -> Result<Shape, Refusal> {
    let r = 103.932138151;
    let (foot, head) = (towards(SHEER, [5.37456221, 13.76402412], r), [10.08690796, 20.43387046]);
    let stern = [-32.0, SHEER[1] - (r * r - (-32.0f64 - SHEER[0]).powi(2)).sqrt()];
    let f = sketch(
        &side_view(20.0)?,
        stern,
        &[
            Turn(SHEER[0], SHEER[1], foot[0], foot[1]),
            Line(head[0], head[1]),
            Line(34.0, 27.6039613155),
            Line(34.0, -1.0),
            Line(-32.0, -1.0),
            Line(stern[0], stern[1]),
        ],
    )?;
    common(&hull()?, &extrude(&f, Vec3::new(0.0, -40.0, 0.0))?)
}

/// The hull and the gunwale in one, the hollow edge between them rounded.
fn hull_and_gunwale() -> Result<Shape, Refusal> {
    let below = hull_below_gunwale()?;
    let s = fuse(&below, &gunwale()?)?;
    let roots = creases(&s, true, |_| true)?;
    fillet_edges(&s, &roots, RIM)
}

/// The well's side wall (y > 0), its net from the stern to past the stem, each row from below the
/// floor to above the sheer. The other side is its mirror image.
const WELL_U_KNOTS: [f64; 10] =
    [0.0, 0.505209458052, 0.51294056027, 0.520671662488, 0.536133866924, 0.567058275796, 0.628907093539, 0.752604729026, 0.876302364513, 1.0];
const WELL_U_MULTS: [i32; 10] = [4, 2, 1, 1, 1, 1, 2, 2, 2, 4];
const WELL_V_MULTS: [i32; 4] = [4, 2, 2, 4];
#[rustfmt::skip]
const WELL: [[[f64; 3]; 8]; 16] = [
    [[-24.879234462, 4.699998315, 0.957623655], [-26.433925898, 6.468162523, 4.269618285], [-27.962796985, 8.099364509, 7.519928803], [-29.608582948, 10.126880403, 13.737204362], [-29.762690366, 10.623046855, 16.937129393], [-29.920944607, 11.41827102, 23.538423939], [-29.928452926, 11.712604355, 26.845452781], [-29.937859907, 12.008832577, 30.177858809]],
    [[-16.541927549, 5.200550279, 1.387117631], [-17.903548768, 7.239600954, 4.305056938], [-19.211525295, 9.061705896, 7.589539386], [-20.039094679, 11.169253466, 13.686027796], [-19.607771394, 11.580887812, 16.850624436], [-19.204538994, 12.104976612, 23.440141338], [-19.237503966, 12.219531529, 26.73585008], [-19.271684035, 12.331340879, 30.073451249]],
    [[-6.818412085, 5.744965464, 1.334251455], [-8.8938522, 8.041599308, 4.386277541], [-10.913957069, 9.966611174, 7.667475144], [-11.525460721, 12.108446692, 13.636921814], [-10.207354867, 12.475872894, 16.761137558], [-8.942439126, 12.770896037, 23.345099425], [-8.998518658, 12.712133383, 26.630945979], [-9.055211859, 12.650021345, 29.966840567]],
    [[0.229334335, 6.091911366, 1.768990676], [-0.687177357, 8.828193898, 4.396051809], [-1.561706146, 11.004091164, 7.725162529], [-0.749428376, 13.269529788, 13.586959469], [0.864455952, 13.529176548, 16.67121046], [2.394975227, 13.511388745, 23.238992072], [2.310455656, 13.266804044, 26.515001746], [2.227084565, 13.008730669, 29.855389345]],
    [[0.404365869, 6.129260877, 1.730909819], [-0.464057324, 8.839812185, 4.399199809], [-1.304896666, 11.030474381, 7.723717181], [-0.452425275, 13.301459598, 13.596111143], [1.170064789, 13.555211396, 16.680625504], [2.70881202, 13.529149814, 23.237497903], [2.624892799, 13.279357784, 26.511217386], [2.541705335, 13.01676186, 29.851471352]],
    [[0.773034468, 6.176953554, 1.685151355], [-0.004980122, 8.860509253, 4.404096685], [-0.77359578, 11.075722544, 7.723003672], [0.163278653, 13.355638199, 13.608487523], [1.801623388, 13.598399375, 16.692671393], [3.355072115, 13.554884604, 23.233844898], [3.271251877, 13.295081267, 26.504205704], [3.187643396, 13.023107052, 29.844331592]],
    [[1.401280906, 6.240618642, 1.599772725], [0.78948456, 8.872744857, 4.413376888], [0.156285856, 11.130270442, 7.721772859], [1.245370397, 13.423506779, 13.633311237], [2.908034528, 13.644908193, 16.717279011], [4.483762975, 13.570764686, 23.228601386], [4.399967941, 13.2949922, 26.492717827], [4.31543683, 13.007964157, 29.83256139]],
    [[2.640160405, 6.261666183, 1.447668126], [2.373138025, 8.815424663, 4.434433609], [2.046668883, 11.142774702, 7.723636084], [3.460730099, 13.448711979, 13.681457687], [5.15889911, 13.623391354, 16.764241051], [6.765478178, 13.487261993, 23.220509155], [6.679575025, 13.185246243, 26.473531344], [6.591332643, 12.872239985, 29.812668734]],
    [[3.639845152, 6.120942126, 1.375787025], [3.702272701, 8.625891644, 4.45252519], [3.688575515, 10.980751371, 7.731088017], [5.408256263, 13.26868934, 13.725874028], [7.116278978, 13.39895373, 16.807416101], [8.729152618, 13.212943231, 23.218823555], [8.640184173, 12.898657186, 26.463303457], [8.547302698, 12.5712307, 29.801949734]],
    [[5.557074997, 5.682483634, 1.222715555], [6.305540782, 8.069960106, 4.496126981], [6.962379985, 10.412350788, 7.751899822], [9.314563675, 12.610755027, 13.817578432], [11.019005578, 12.656781633, 16.89647637], [12.624556802, 12.385383554, 23.223195006], [12.53137071, 12.059608596, 26.452331005], [12.430269629, 11.715557971, 29.78937735]],
    [[6.697994448, 5.175065192, 1.236223488], [7.968865445, 7.46445258, 4.52207793], [9.137121834, 9.703866611, 7.776379816], [11.944170696, 11.766778755, 13.876266301], [13.613217464, 11.765427258, 16.954034717], [15.184078829, 11.457909239, 23.236203146], [15.090158587, 11.142338332, 26.456540689], [14.984138484, 10.803468928, 29.793602876]],
    [[8.775322478, 3.933748419, 1.189167129], [11.049155874, 5.824476491, 4.594277915], [13.206557902, 7.661222773, 7.840547029], [16.871399044, 9.293145719, 13.995827832], [18.450238816, 9.233044143, 17.069539806], [19.953982443, 8.911599933, 23.284471662], [19.881337976, 8.641252098, 26.490531043], [19.788578467, 8.345097978, 29.827015711]],
    [[9.684674216, 3.189815736, 1.282201903], [12.471955407, 4.788801862, 4.623424004], [15.110105599, 6.319963844, 7.880101781], [19.182262283, 7.65247743, 14.048801862], [20.705321918, 7.58388925, 17.121195243], [22.173803346, 7.287496688, 23.319236051], [22.122058362, 7.05301268, 26.519471054], [22.046649301, 6.794176429, 29.857060856]],
    [[11.39422432, 1.49299035, 1.38297078], [14.969259354, 2.342590361, 4.694132992], [18.424054843, 3.146975688, 7.96656632], [23.168926077, 3.779732462, 14.15093206], [24.599611789, 3.714542082, 17.216151403], [26.053088151, 3.503711549, 23.407238845], [26.075372218, 3.351774796, 26.601754668], [26.076398298, 3.185284842, 29.940561071]],
    [[12.13524265, 0.523273496, 1.541510207], [16.051810561, 0.929713378, 4.717835437], [19.840276189, 1.304990243, 8.011019739], [24.855866856, 1.534163893, 14.193006529], [26.249542777, 1.483363449, 17.254883833], [27.72131978, 1.336213821, 23.459784159], [27.796397625, 1.232787092, 26.65451281], [27.854747067, 1.1206368, 29.994516269]],
    [[12.874634388, -0.588510934, 1.551960355], [16.903038844, -0.631617471, 4.755709861], [20.944163358, -0.673479504, 8.054378391], [26.144577664, -0.845203305, 14.232625484], [27.51571798, -0.892540878, 17.286912149], [29.045235318, -0.987241015, 23.517064893], [29.191399789, -1.044416795, 26.716809792], [29.332184049, -1.104252611, 30.057070842]],
];
/// The profile of the well's stern wall, in the side view.
const WELL_STERN: [[f64; 2]; 6] = [
    [-26.7025899295, 9.2065136789], [-26.8340835171, 9.6348233865], [-26.9536377007, 10.0611412883],
    [-27.2458485149, 11.2289402253], [-27.3946430857, 11.981267919], [-27.5117475266, 12.7417874517],
];
const WELL_STERN_KNOTS: [f64; 2] = [0.363368327232; 2];
/// The radius of the rounds at the well's floor, and of those up its corners.
const WELL_FLOOR: f64 = 1.0;
const WELL_CORNER: f64 = 0.6;

/// The well's floor and what is over it, seen from the side: level, up a ramp, over a round on to
/// the bow deck.
fn over_floor() -> Result<Shape, Refusal> {
    let crest = [10.856747205, 13.641213329];
    let f = sketch(
        &side_view(20.0)?,
        [-40.0, 8.5],
        &[
            Line(6.0, 8.5),
            Line(crest[0] - 0.8167244002, crest[1] + 0.577027949),
            Turn(crest[0], crest[1], crest[0] - BOW[0], crest[1] - BOW[2]),
            Line(40.0, (10.948357 + BOW[0] * 40.0) / -BOW[2]),
            Line(40.0, 45.0),
            Line(-40.0, 45.0),
            Line(-40.0, 8.5),
        ],
    )?;
    extrude(&f, Vec3::new(0.0, -40.0, 0.0))
}

/// What is over the floor on the well's side of one of its side walls, the edges at the floor and
/// the foot of the ramp rounded by one ball.
fn well_side(side: f64) -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = WELL.iter().flatten().map(|p| Pnt::new(p[0], side * p[1], p[2])).collect();
    let wall = BSplineSurface::new(&poles, 8, &WELL_U_KNOTS, &HULL_V_KNOTS, &WELL_U_MULTS, &WELL_V_MULTS, 3, 3, false, false)?;
    let inside = extrude(&natural(&wall)?, Vec3::new(0.0, side * -40.0, 0.0))?;
    let s = common(&over_floor()?, &inside)?;
    let foot = |p: &Pnt| (p.x() - 6.0).hypot(p.z() - 8.5) < 1e-6;
    let floor = creases(&s, false, |p| foot(p) || p.z() < 21.0 && p.y() * side > -1.5 && p.x() > -29.0 && p.x() < 29.0)?;
    fillet_edges(&s, &floor, WELL_FLOOR)
}

/// What is forward of the well's stern wall, the round at its foot in the side view already.
fn well_stern() -> Result<Shape, Refusal> {
    let ([x, z], top) = (WELL_STERN[0], WELL_STERN[5]);
    let foot = [x + (WELL_FLOOR.powi(2) - (9.5 - z).powi(2)).sqrt(), 9.5];
    let f = sketch(
        &side_view(20.0)?,
        [foot[0], 8.5],
        &[
            Turn(foot[0], foot[1], WELL_STERN[0][0], WELL_STERN[0][1]),
            Spline(&WELL_STERN, &WELL_STERN_KNOTS),
            Line(-8.0, top[1]),
            Line(4.0, 29.0),
            Line(40.0, 29.0),
            Line(40.0, 8.5),
            Line(foot[0], 8.5),
        ],
    )?;
    extrude(&f, Vec3::new(0.0, -40.0, 0.0))
}

/// The room the well takes, over its floor and past the sheer.
fn well() -> Result<Shape, Refusal> {
    let sides = common(&well_side(1.0)?, &well_side(-1.0)?)?;
    common(&sides, &well_stern()?)
}

/// The hull with the well cut into it: the rim rounded first, then the well's three corners from the
/// sheer down to where the rounds at its floor run out.
fn hull_with_well() -> Result<Shape, Refusal> {
    let s = cut(&hull_and_gunwale()?, &well()?)?;
    // (the gunwale's outer rounds meet over the ramp at shallow angles, further out)
    let rim = creases(&s, false, |p| p.z() > 10.0 && p.y().abs() < 14.0)?;
    let s = fillet_edges(&s, &rim, RIM)?;
    let corners = creases(&s, true, |p| p.x() < -25.0 && p.y().abs() > 5.0 || p.x() > 26.0 && p.y().abs() < 1e-3)?;
    fillet_edges(&s, &corners, WELL_CORNER)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut s = parts::add_rod_holder(hull_with_well()?)?;
    s = parts::add_hawsepipes(s)?;
    s = cut(&s, &parts::drain()?)?;
    s = bottom::cut_bottom_text(s)?;
    s = stern::add_stern_nameplate(s)?;
    for room in house::rooms_in_hull()? {
        s = cut(&s, &room)?;
    }
    let mut h = house::house()?;
    let (chim_out, chim_bore) = parts::chimney()?;
    h = fuse(&h, &chim_out)?;
    h = cut(&h, &chim_bore)?;
    h = fuse(&h, &parts::wheel()?)?;
    h = back_text::cut_back_text(h)?;
    fuse(&s, &h)
}

#[cfg(test)]
mod stages {
    /// The stage built so far, to STEP at `BENCHY_OUT`, to be measured against the reference cut
    /// to the same region (not a check: run by hand with --ignored).
    #[test]
    #[ignore]
    fn write_stage() {
        let s = match std::env::var("BENCHY_STAGE").as_deref() {
            Ok("gunwale") => super::gunwale(),
            Ok("band") => super::hull_and_gunwale(),
            Ok("wellside") => super::well_side(1.0),
            Ok("well") => super::well(),
            Ok("boat") => super::hull_with_well(),
            Ok("house") => super::house::house(),
            Ok("full") => super::build(),
            _ => super::hull(),
        }
        .unwrap();
        let out = std::env::var("BENCHY_OUT").unwrap_or_else(|_| "benchy-stage.step".into());
        std::fs::write(out, occt_io::write_step(&s, "benchy").unwrap()).unwrap();
    }
}
