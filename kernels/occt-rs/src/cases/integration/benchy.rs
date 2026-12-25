//! #3DBenchy, the original from its designer's CAD file (1385 faces), built stage by stage from
//! numbers measured on the reference (its nets, planes and radii; nothing is read at run time).
//!
//! Built so far: the hull. Its side is the reference's own 12 × 6 bicubic net, the other side
//! its mirror image; the transom is ruled across between the two nets' first rows (it lies on
//! the extrusion of their profile across the boat, as the reference's does); the keel z = 0 and
//! the plane z = 30 close it, and the stem and the transom's two corners are rounded to 2.
//!
//! Refused until the rest is built: the gunwale, the deck well, the wheelhouse, the small parts
//! and the lettering. A pass is the original itself, within 2e-5.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BSplineSurface, Curve, GeomSurface, HSurface, Plane, Surface};
use occt_gp::{Ax3, Dir, Pnt};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};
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

/// The hull up to z = 30: both sides, the transom, the keel and the top, the stem and the
/// transom's corners rounded.
fn hull() -> Result<Shape, Refusal> {
    let side = |sign: f64| -> Result<BSplineSurface, Refusal> {
        let poles: Vec<Pnt> = HULL.iter().flatten().map(|p| pnt([p[0], sign * p[1], p[2]])).collect();
        Ok(BSplineSurface::new(&poles, 6, &HULL_U_KNOTS, &HULL_V_KNOTS, &HULL_U_MULTS, &HULL_V_MULTS, 3, 3, false, false)?)
    };
    let (port, starboard) = (side(1.0)?, side(-1.0)?);
    // the transom: each ruling across the boat at one point of the rows' common profile
    let poles: Vec<Pnt> = HULL[0].iter().flat_map(|p| [pnt(*p), pnt([p[0], -p[1], p[2]])]).collect();
    let transom = BSplineSurface::new(&poles, 2, &HULL_V_KNOTS, &[0.0, 1.0], &HULL_V_MULTS, &[2, 2], 3, 1, false, false)?;
    let keel = level_cap(0.0, &[port.v_iso(0.0)?, starboard.v_iso(0.0)?, transom.u_iso(0.0)?])?;
    let top = level_cap(30.0, &[port.v_iso(1.0)?, starboard.v_iso(1.0)?, transom.u_iso(1.0)?])?;
    let solid = sewn_solid(&[natural(&port)?, natural(&starboard)?, natural(&transom)?, keel, top])?;

    let stem = edge_with_midpoint(&solid, |p| p.y().abs() < 1e-6 && p.x() > 20.0)?;
    let corner = |s: f64| edge_with_midpoint(&solid, move |p| p.x() < -24.0 && p.y() * s > 5.0 && p.z() > 1.0 && p.z() < 29.0);
    fillet_edges(&solid, &[stem, corner(1.0)?, corner(-1.0)?], HULL_ROUND)
}
pub fn build() -> Result<Shape, Refusal> {
    let _hull = hull()?;
    Err("occt-rs has built #3DBenchy's hull from the reference's net, its stem and transom rounded; \
         the gunwale, deck well, wheelhouse, small parts and lettering are not built yet, and a pass \
         needs the original"
        .into())
}

#[cfg(test)]
mod stages {
    /// The stage built so far, to STEP at `BENCHY_OUT`, to be measured against the reference cut
    /// to the same region (not a check: run by hand with --ignored).
    #[test]
    #[ignore]
    fn write_stage() {
        let s = super::hull().unwrap();
        let out = std::env::var("BENCHY_OUT").unwrap_or_else(|_| "benchy-stage.step".into());
        std::fs::write(out, occt_io::write_step(&s, "benchy").unwrap()).unwrap();
    }
}
