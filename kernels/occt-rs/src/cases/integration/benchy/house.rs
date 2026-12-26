//! What stands on #3DBenchy's hull: the wheelhouse with its door, windows and roof, and the cargo
//! box behind it.
//!
//! Every wall leans, so a wall is given by its plane, outward normal and distance from the origin,
//! as measured from the reference.

use super::{creases, sketch, Seg::Arc as Turn, Seg::Line};
use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_topo::Shape;

type V3 = [f64; 3];

/// Port side wall, back wall, front wall and the front of the dashboard: outward normals (the
/// dashboard's into the room). The starboard side is the port one's mirror image.
const SIDE: V3 = [-0.0554510, 0.9981182, -0.0261769];
const BACK: V3 = [-0.9996573, 0.0, -0.0261769];
const FRONT: V3 = [0.9969173, 0.0, -0.0784591];
const SIDE_AT: f64 = 7.152480;
const BACK_AT: f64 = 6.775097;
const FRONT_AT: f64 = 10.299188;
const DASH_AT: f64 = 5.806895;
const DASH_TOP: f64 = 20.5;
const WALL: f64 = 2.0;
const CEILING: f64 = 36.613651;
const DECK: f64 = 8.5;
/// The hull is solid from here up to the deck: what stands on the deck starts inside it.
const FOOTING: f64 = 8.0;
/// How far the door's and the windows' frames stand out.
const PROUD: f64 = 0.3;

/// The roof's upward normal and its long direction, the height of its top along the normal.
const ROOF: V3 = [-0.0958458, 0.0, 0.9953962];
const ROOF_ALONG: V3 = [0.9953962, 0.0, 0.0958458];
const ROOF_TOP: f64 = 38.797324;
const ROOF_THICK: f64 = 3.0;

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// `p` and so far along `d`.
fn on(p: V3, d: V3, t: f64) -> V3 {
    [p[0] + t * d[0], p[1] + t * d[1], p[2] + t * d[2]]
}

fn pnt(p: V3) -> Pnt {
    Pnt::new(p[0], p[1], p[2])
}

fn axes(o: V3, n: V3, x: V3) -> Result<Ax2, Refusal> {
    Ok(Ax2::new(pnt(o), Dir::new(n[0], n[1], n[2])?, Dir::new(x[0], x[1], x[2])?)?)
}

/// A sketch on `n . p = from` with its first axis `x`, about the point `o`'s foot there, swept
/// along `n` to `n . p = to`.
fn boss(o: V3, n: V3, x: V3, (from, to): (f64, f64), start: [f64; 2], segs: &[super::Seg]) -> Result<Shape, Refusal> {
    let foot = on(o, n, from - dot(n, o));
    let f = sketch(&axes(foot, n, x)?, start, segs)?;
    let l = to - from;
    extrude(&f, Vec3::new(l * n[0], l * n[1], l * n[2]))
}

/// Where the planes `n . p = d` of two walls across y meet, in the side view.
fn meet((n, d): (V3, f64), (m, e): (V3, f64)) -> [f64; 2] {
    let det = n[0] * m[2] - n[2] * m[0];
    [(d * m[2] - e * n[2]) / det, (n[0] * e - m[0] * d) / det]
}

fn level(z: f64) -> (V3, f64) {
    ([0.0, 0.0, 1.0], z)
}

/// The points of a side view swept across the boat.
fn across(profile: &[[f64; 2]]) -> Result<Shape, Refusal> {
    let segs: Vec<_> = profile[1..].iter().chain(&profile[..1]).map(|p| Line(p[0], p[1])).collect();
    extrude(&sketch(&super::side_view(20.0)?, profile[0], &segs)?, Vec3::new(0.0, -40.0, 0.0))
}

/// What is between the wheelhouse's side walls, `inside` of them.
fn between_sides(s: &Shape, inside: f64) -> Result<Shape, Refusal> {
    let mut s = s.clone();
    for side in [1.0, -1.0] {
        let n = [SIDE[0], side * SIDE[1], SIDE[2]];
        let x = cross([0.0, 0.0, 1.0], n);
        let square = [Line(40.0, -40.0), Line(40.0, 40.0), Line(-40.0, 40.0), Line(-40.0, -40.0)];
        let at = SIDE_AT - inside;
        s = common(&s, &boss([0.0; 3], n, x, (at - 30.0, at), [-40.0, -40.0], &square)?)?;
    }
    Ok(s)
}

/// The room, from `floor` up, over the dashboard forward.
pub(super) fn room(floor: f64) -> Result<Shape, Refusal> {
    let (back, front, dash) = ((BACK, BACK_AT - WALL), (FRONT, FRONT_AT - WALL), (FRONT, DASH_AT));
    let (floor, top, ceiling) = (level(floor), level(DASH_TOP), level(CEILING));
    let profile =
        [meet(back, floor), meet(dash, floor), meet(dash, top), meet(front, top), meet(front, ceiling), meet(back, ceiling)];
    between_sides(&across(&profile)?, WALL)
}

/// The roof's plate, its corners and its upper edge rounded.
fn roof() -> Result<Shape, Refusal> {
    let (back, front) = (-5.288449, 17.710104);
    let side = |u: f64| (8.896676 + 0.0577171 * u) / 0.9983330;
    let foot = [
        Line(front, -side(front)),
        Line(front, side(front)),
        Line(back, side(back)),
        Line(back, -side(back)),
    ];
    let bottom = ROOF_TOP - ROOF_THICK;
    let s = boss([0.0; 3], ROOF, ROOF_ALONG, (bottom, ROOF_TOP), [back, -side(back)], &foot)?;
    let up = |p: &Pnt| dot(ROOF, [p.x(), p.y(), p.z()]);
    let corners = creases(&s, false, |p| (up(p) - bottom - ROOF_THICK / 2.0).abs() < 1e-6)?;
    let s = fillet_edges(&s, &corners, 1.4)?;
    let edge = creases(&s, false, |p| up(p) > ROOF_TOP - 1e-6)?;
    fillet_edges(&s, &edge, 0.4)
}

/// The walls outside, solid, with the roof on them and its rounds under the eaves.
pub(super) fn walls_and_roof() -> Result<Shape, Refusal> {
    let (back, front, under) = ((BACK, BACK_AT), (FRONT, FRONT_AT), (ROOF, ROOF_TOP - ROOF_THICK / 2.0));
    let foot = level(FOOTING);
    let s = across(&[meet(back, foot), meet(front, foot), meet(front, under), meet(back, under)])?;
    let s = between_sides(&s, 0.0)?;
    let posts = creases(&s, false, |p| p.z() > FOOTING + 5.0 && p.z() < 30.0)?;
    let s = fuse(&fillet_edges(&s, &posts, 0.5)?, &roof()?)?;
    let eaves = creases(&s, true, |_| true)?;
    let s = fillet_edges(&s, &eaves, 0.75)?;
    // The roof hardly stands out over the walls: its lower round rolls on those under the eaves.
    let bottom = ROOF_TOP - ROOF_THICK;
    let edge = creases(&s, false, |p| (dot(ROOF, [p.x(), p.y(), p.z()]) - bottom).abs() < 1e-6)?;
    fillet_edges(&s, &edge, 0.4)
}

/// The door's arch on the port side (`side` 1) or starboard (-1), so much wider than the opening,
/// from the wall's distance `from` to `to`.
fn door(side: f64, wider: f64, (from, to): (f64, f64), down: f64) -> Result<Shape, Refusal> {
    let mirror = |v: V3| [v[0], side * v[1], v[2]];
    let centre = mirror([2.225761, 5.005702, 27.519669]);
    let r = 4.5 + wider;
    let n = mirror(SIDE);
    // The jambs' normals, into the opening; the first is the sketch's first axis.
    let (aft, fore) = (mirror([0.9981184, 0.0561000, 0.0247470]), mirror([-0.9953769, -0.0532015, 0.0799657]));
    let up = cross(n, aft);
    let up = if up[2] > 0.0 { 1.0 } else { -1.0 };
    let f = [dot(fore, aft), dot(fore, cross(n, aft))];
    let f = f.map(|c| c / f[0].hypot(f[1]));
    let l = down / (up * f[0]).abs();
    let (a, b) = ([-r, 0.0], [-r * f[0], -r * f[1]]);
    // along the forward jamb, downwards
    let d = [up * -f[1] * f[0].signum(), up * f[0] * f[0].signum()].map(|k| -k);
    let foot = [b[0] + l * d[0], b[1] + l * d[1]];
    let segs = [Line(a[0], a[1]), Turn(0.0, 0.0, 0.0, up * r), Turn(0.0, 0.0, b[0], b[1]), Line(foot[0], foot[1]), Line(-r, -up * down)];
    boss(centre, n, aft, (from, to), [-r, -up * down], &segs)
}

/// A rectangle with corners of radius `r` about the first axis, from `low` to `high` on the second.
fn rounded((low, high): (f64, f64), half: f64, r: f64) -> ([f64; 2], [super::Seg<'static>; 8]) {
    let (a, b, c) = (half - r, low + r, high - r);
    let segs = [
        Line(a, low),
        Turn(a, b, half, b),
        Line(half, c),
        Turn(a, c, a, high),
        Line(-a, high),
        Turn(-a, c, -half, c),
        Line(-half, b),
        Turn(-a, b, -a, low),
    ];
    ([-a, low], segs)
}

/// The window's opening ahead and its frame: a level tunnel through a frame that stands on the wall.
fn front_window() -> Result<(Shape, Shape), Refusal> {
    let y = [0.0, 1.0, 0.0];
    let (start, segs) = rounded((24.610933, 34.111648), 5.25, 0.5);
    let opening = boss([0.0; 3], [1.0, 0.0, 0.0], y, (9.0, 14.5), start, &segs)?;
    let (start, segs) = rounded((24.021302, 36.551210), 6.75, 0.5);
    let frame = boss([0.0; 3], FRONT, y, (FRONT_AT - WALL / 2.0, FRONT_AT + PROUD), start, &segs)?;
    Ok((opening, frame))
}

/// The round window aft and its frame, square to the wall.
fn back_window() -> Result<(Shape, Shape), Refusal> {
    let tube = |r: f64, (from, to): (f64, f64)| {
        let o = [-18.486985, 0.0, 26.953209];
        let foot = on(o, BACK, from - dot(BACK, o));
        cylinder(axes(foot, BACK, [0.0, 1.0, 0.0])?, r, to - from)
    };
    Ok((tube(4.5, (BACK_AT - WALL - 0.5, BACK_AT + 1.0))?, tube(6.0, (BACK_AT - WALL / 2.0, BACK_AT + PROUD))?))
}

const BOX_CORNER: f64 = 1.285;

/// The cargo box outside: leaning walls that end in an upright band.
fn cargo_box() -> Result<Shape, Refusal> {
    let (aft, side, lean) = ((-16.729486, -17.998376), (4.775150, 5.998376), (0.9961947, 0.0871557));
    let ahead = -6.5;
    // the leaning aft and side walls at the height z
    let x = |z: f64| (aft.0 - lean.1 * z) / lean.0;
    let y = |z: f64| (side.0 + lean.1 * z) / lean.0;
    let (low, high) = (FOOTING, 17.0);
    let back = across(&[[x(low), low], [ahead, low], [ahead, high], [x(high), high]])?;
    let segs = [Line(y(low), low), Line(y(high), high), Line(-y(high), high), Line(-y(low), low)];
    let sides = boss([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], (-25.0, -6.0), [-y(low), low], &segs)?;
    let posts = |s: &Shape| creases(s, false, |p| p.x() < -16.0 && p.z() > low + 1.0 && p.z() < 14.0);
    let leaning = common(&back, &sides)?;
    let leaning = fillet_edges(&leaning, &posts(&leaning)?, BOX_CORNER)?;
    let band = box_corners(Pnt::new(aft.1, -side.1, low), Pnt::new(ahead, side.1, 15.5))?;
    let band = fillet_edges(&band, &posts(&band)?, BOX_CORNER)?;
    common(&leaning, &band)
}

/// Inside the cargo box, down into the hull.
pub(super) fn cargo_hold() -> Result<Shape, Refusal> {
    box_corners(Pnt::new(-15.997837, -3.997837, 6.5), Pnt::new(-8.994837, 3.997837, 20.0))
}

/// Wheelhouse and cargo box, hollow, from the footing up.
pub(super) fn house() -> Result<Shape, Refusal> {
    let mut s = walls_and_roof()?;
    let mut holes = vec![room(FOOTING - 1.0)?];
    let (front, front_frame) = front_window()?;
    let (back, back_frame) = back_window()?;
    let frame = (SIDE_AT - WALL / 2.0, SIDE_AT + PROUD);
    for f in [front_frame, back_frame, door(1.0, 1.5, frame, 19.5)?, door(-1.0, 1.5, frame, 19.5)?] {
        s = fuse(&s, &f)?;
    }
    let through = (SIDE_AT - WALL - 0.5, SIDE_AT + 1.0);
    holes.extend([front, back, door(1.0, 0.0, through, 21.0)?, door(-1.0, 0.0, through, 21.0)?]);
    for h in &holes {
        s = cut(&s, h)?;
    }
    fuse(&s, &cut(&cargo_box()?, &cargo_hold()?)?)
}

/// What of the hull is in the way of the rooms: the ramp's foot inside the wheelhouse, the deck
/// under the cargo hold.
pub(super) fn rooms_in_hull() -> Result<Vec<Shape>, Refusal> {
    Ok(vec![room(DECK)?, cargo_hold()?])
}
