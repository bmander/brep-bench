//! Generate stock outlines from flat dimensions and bend stations.
use mechacad_kernel::{
    Placement, Refusal,
    ops::{PrismaticStock, Profile, Segment, Uv},
};
type Check<T> = Result<T, Refusal>;
pub const X: [f64; 3] = [1., 0., 0.];
pub const Y: [f64; 3] = [0., 1., 0.];
pub const Z: [f64; 3] = [0., 0., 1.];

pub fn plate(
    p: Placement,
    depth: f64,
    edges: Vec<Segment>,
    holes: &[(Uv, f64)],
) -> Check<PrismaticStock> {
    let outline = Profile::new(p, edges)?;
    let mut openings = vec![];
    for &([x, y], r) in holes {
        openings.push(slot(p, x, [y, y], r)?)
    }
    Ok(PrismaticStock {
        outline,
        depth,
        openings,
    })
}

pub fn outline(vertices: &[Uv], arcs: &[(usize, Uv, f64)]) -> Vec<Segment> {
    let mut edges = vec![];
    for (i, &p) in vertices.iter().enumerate() {
        let q = vertices[(i + 1) % vertices.len()];
        if let Some(&(_, middle, weight)) = arcs.iter().find(|&&(k, _, _)| i == k) {
            if weight < W {
                halves(&mut edges, p, middle, q, weight)
            } else {
                edges.push(Segment::conic([p, middle, q], weight))
            }
        } else if p != q {
            edges.push(Segment::line(p, q))
        }
    }
    edges
}
pub const W: f64 = std::f64::consts::FRAC_1_SQRT_2;
pub fn slot(p: Placement, x: f64, [a, b]: Uv, r: f64) -> Check<Profile> {
    Profile::new(
        p,
        outline(
            &[
                [x + r, a],
                [x + r, b],
                [x, b + r],
                [x - r, b],
                [x - r, a],
                [x, a - r],
            ],
            &[
                (1, [x + r, b + r], W),
                (2, [x - r, b + r], W),
                (4, [x - r, a - r], W),
                (5, [x + r, a - r], W),
            ],
        ),
    )
}
// Split the minor circular arc at its bisector, retaining unit endpoint weights.
fn halves(out: &mut Vec<Segment>, p: Uv, m: Uv, q: Uv, w: f64) {
    let a: Uv = std::array::from_fn(|i| (p[i] + w * m[i]) / (1. + w));
    let b: Uv = std::array::from_fn(|i| (q[i] + w * m[i]) / (1. + w));
    let c: Uv = std::array::from_fn(|i| (a[i] + b[i]) * 0.5);
    let t = ((1. + w) * 0.5).sqrt();
    out.push(Segment::conic([p, a, c], t));
    out.push(Segment::conic([c, b, q], t));
}
pub fn bend(p: Placement, width: f64, r: f64, t: f64, a: Uv, b: Uv) -> Check<PrismaticStock> {
    let radius = |u: Uv, r: f64| u.map(|v| v * r);
    let w2 = (1. + a[0] * b[0] + a[1] * b[1]) * 0.5;
    let m = [(a[0] + b[0]) / (2. * w2), (a[1] + b[1]) / (2. * w2)];
    let mut edges = vec![];
    halves(
        &mut edges,
        radius(a, r),
        radius(m, r),
        radius(b, r),
        w2.sqrt(),
    );
    edges.push(Segment::line(radius(b, r), radius(b, r + t)));
    halves(
        &mut edges,
        radius(b, r + t),
        radius(m, r + t),
        radius(a, r + t),
        w2.sqrt(),
    );
    edges.push(Segment::line(radius(a, r + t), radius(a, r)));
    plate(p, width, edges, &[])
}

pub struct Enclosure {
    pub plan: [f64; 5],
    pub web: [f64; 6],
    pub back: f64,
    pub holes: [(Uv, f64); 6],
    pub slots: [f64; 2],
    pub run: (Uv, f64),
    pub lip: [f64; 4],
    pub recess: [f64; 7],
    pub mount: f64,
    pub near: f64,
    pub far: f64,
    pub feet: [f64; 7],
    pub rounded: usize,
    pub left: f64,
    pub right: f64,
    pub flange: [f64; 6],
    pub port: [f64; 2],
    pub port_radius: f64,
    pub pattern: [f64; 2],
    pub inset: f64,
    pub bolt: f64,
    pub assembly: Placement,
}

pub fn enclosure(drawing: Enclosure) -> mechacad_kernel::Build {
    let [l, r, front, back, overall]: [f64; 5] = drawing.plan;
    let [base, t, b, notch, web, drop] = drawing.web;
    let z = 76.2;
    let arc = b + t;
    let end = drawing.back;
    let p = Placement::new([0., 0., z], X, Y)?;
    let mut deck = plate(
        p,
        t,
        outline(
            &[
                [l, front],
                [l + notch, front],
                [l + notch, web],
                [r - notch, web],
                [r - notch, front],
                [r, front],
                [r, back],
                [r - notch, back],
                [r - notch, end],
                [l + notch, end],
                [l + notch, back],
                [l, back],
            ],
            &[],
        ),
        &drawing.holes,
    )?;
    for x in drawing.slots {
        deck.openings
            .push(slot(p, x, drawing.run.0, drawing.run.1)?);
    }
    let mut pieces = vec![deck];
    let mut joints = vec![];
    for (i, (side, out, y)) in [(l, -1., l - arc), (r, 1., r + b)].into_iter().enumerate() {
        let j = pieces.len();
        pieces.push(bend(
            Placement::new([side, back, z + arc], X, Z)?,
            back - front,
            b,
            t,
            [0., -1.],
            [out, 0.],
        )?);
        let p = Placement::new([y, 0., 0.], Y, Z)?;
        let [bevel, corner, h, upper] = drawing.lip;
        let wall = if i == 0 {
            let h = upper - bevel;
            plate(
                p,
                t,
                outline(
                    &[
                        [front, z + arc],
                        [back, z + arc],
                        [back, h],
                        [back - bevel, upper],
                        [front + bevel, upper],
                        [front, h],
                    ],
                    &[],
                ),
                &[],
            )?
        } else {
            let [a, c, d, e, f, g, k] = drawing.recess;
            let mount = drawing.mount;
            let top = h + corner;
            plate(
                p,
                t,
                outline(
                    &[
                        [front, z + arc],
                        [back, z + arc],
                        [back, h],
                        [back - corner, top],
                        [g, top],
                        [f, k],
                        [e, k],
                        [e, mount],
                        [d, mount],
                        [d, k],
                        [c, k],
                        [a, top],
                        [front + corner, top],
                        [front, h],
                    ],
                    &[(2, [back, top], W), (12, [front, top], W)],
                ),
                &[],
            )?
        };
        pieces.push(wall);
        joints.extend([[0, j], [j, j + 1]]);
    }
    for (i, (position, sign, foot)) in [(web, -1., drawing.near), (end, 1., drawing.far)]
        .into_iter()
        .enumerate()
    {
        let j = pieces.len();
        pieces.push(bend(
            Placement::new([l + notch, position, z - b], Y, Z)?,
            r - l - 2. * notch,
            b,
            t,
            [0., 1.],
            [sign, 0.],
        )?);
        let p = Placement::new([0., position + if sign < 0. { -b } else { arc }, 0.], X, Z)?;
        let low = base + arc;
        pieces.push(plate(
            p,
            t,
            outline(
                &[
                    [l, low],
                    [r, low],
                    [r, drop],
                    [r - notch, drop],
                    [r - notch, z - b],
                    [l + notch, z - b],
                    [l + notch, drop],
                    [l, drop],
                ],
                &[],
            ),
            &[],
        )?);
        pieces.push(bend(
            Placement::new([l, foot, low], Y, Z)?,
            r - l,
            b,
            t,
            [-sign, 0.],
            [0., -1.],
        )?);
        let p = Placement::new([0., 0., base], X, Y)?;
        let [corner, x1, x2, cut, step, drill, radius] = drawing.feet;
        let y = |d: f64| if i == 0 { d } else { overall - d };
        let round = i == drawing.rounded;
        let h = if round { b } else { 0. };
        let mut arcs = vec![];
        if round {
            arcs.extend([(3, [x1, y(0.)], W), (9, [x2, y(0.)], W)])
        }
        // A circular corner specified by chord steps and radius.
        let dy = step - cut;
        let len2 = b * b + dy * dy;
        let w = (1. - len2 / (4. * b * b)).sqrt();
        let k = 0.5 * (1. - w * w).sqrt() / w;
        let u = if step == cut + b {
            0.
        } else {
            b * 0.5 - dy * k
        };
        let v = if step == cut + b { b } else { dy * 0.5 + b * k };
        arcs.extend([(5, [x1 + u, y(cut + v)], w), (7, [x2 - u, y(cut + v)], w)]);
        let wire = outline(
            &[
                [l, foot],
                [l, y(corner)],
                [l + corner, y(0.)],
                [x1 - h, y(0.)],
                [x1, y(h)],
                [x1, y(cut)],
                [x1 + b, y(step)],
                [x2 - b, y(step)],
                [x2, y(cut)],
                [x2, y(h)],
                [x2 + h, y(0.)],
                [r - corner, y(0.)],
                [r, y(corner)],
                [r, foot],
            ],
            &arcs,
        );
        pieces.push(plate(
            p,
            t,
            wire,
            &[
                ([drawing.left, y(drill)], radius),
                ([drawing.right, y(drill)], radius),
            ],
        )?);
        joints.extend([[0, j], [j, j + 1], [j + 1, j + 2], [j + 2, j + 3]]);
    }
    let [x, z, lo, hi, w, c] = drawing.flange;
    let j = pieces.len();
    pieces.push(bend(
        Placement::new([x, hi, z], X, Z)?,
        hi - lo,
        b,
        t,
        [-1., 0.],
        [-W, W],
    )?);
    let p = Placement::from_plane([x - b * W, 0., z + b * W], [-1., 0., 1.], [1., 0., 1.])?;
    let mut holes = vec![(drawing.port, drawing.port_radius)];
    for sy in drawing.pattern {
        for sx in [drawing.inset, w] {
            holes.push(([sx, sy], drawing.bolt));
        }
    }
    pieces.push(plate(
        p,
        t,
        outline(
            &[
                [0., lo],
                [w, lo],
                [w + c, lo + c],
                [w + c, hi - c],
                [w, hi],
                [0., hi],
            ],
            &[(1, [w + c, lo], W), (3, [w + c, hi], W)],
        ),
        &holes,
    )?);
    joints.extend([[4, j], [j, j + 1]]);
    let solids = pieces
        .iter()
        .map(|piece| crate::solid_in::model(mechacad_kernel::Solid::try_from(piece)?))
        .collect::<Check<Vec<_>>>()?;
    drawing.assembly.join_stock(&solids, &joints)
}

/// A plate with a boss whose sides lean and whose corners are rounded.
pub fn drafted_boss(p: Placement, [a, b, r, high, lean]: [f64; 5]) -> mechacad_kernel::Build {
    let plate = p.block_between([-30., -25., 0.], [30., 25., 5.])?;
    let foot = Profile::rounded_rectangle(p.at([0., 0., 5.])?, [a, b], r)?;
    let boss = mechacad_kernel::ops::extrude_drafted(&foot, &[], high, lean.to_radians())?;
    // The union may take over the frame of a face, and edges are picked by height.
    crate::solid_in::combine(&plate, &boss, mechacad_kernel::Boolean::Union)?.seen_from(p)
}
/// An L of two arms of one width, all its corners rounded.
pub fn rounded_l(p: Placement, [long, tall, wide, r]: [f64; 4]) -> Check<Profile> {
    let at = [
        [0., 0.],
        [long, 0.],
        [long, wide],
        [wide, wide],
        [wide, tall],
        [0., tall],
    ];
    let toward = |a: Uv, b: Uv| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].abs() + d[1].abs();
        [a[0] + r * d[0] / l, a[1] + r * d[1] / l]
    };
    let mut edges = vec![];
    for i in 0..6 {
        let [before, a, b] = [at[(i + 5) % 6], at[i], at[(i + 1) % 6]];
        edges.push(Segment::tangent_arc([toward(a, before), a, toward(a, b)])?);
        edges.push(Segment::line(toward(a, b), toward(b, a)));
    }
    Profile::new(p, edges)
}
/// A block on a rectangle of the given half sides, its sides leaning in.
pub fn tapered(p: Placement, half: Uv, height: f64, degrees: f64) -> mechacad_kernel::Build {
    let foot = Profile::rectangle(p, half)?;
    mechacad_kernel::ops::extrude_drafted(&foot, &[], height, degrees.to_radians())
}
/// A plate with a countersunk hole about z.
pub fn countersunk(p: Placement, half: f64) -> mechacad_kernel::Build {
    use mechacad_kernel::ops::{Axis, revolve};
    let plate = p.block_between([-half, -half, 0.], [half, half, 10.])?;
    let side = p.oriented([0., -1., 0.], [1., 0., 0.])?;
    let hole = Profile::polygon(
        side,
        &[[0., -1.], [4., -1.], [4., 6.], [9., 11.], [0., 11.]],
    )?;
    let tool = revolve(&hole, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::combine(&plate, &tool, mechacad_kernel::Boolean::Cut)
}
/// The common part of four balls about the corners of a regular tetrahedron.
pub fn reuleaux(p: Placement, r: f64) -> mechacad_kernel::Build {
    let ball = p.sphere(r)?;
    let mut body = ball.clone();
    for c in [
        [r, 0., 0.],
        [r / 2., r * 3f64.sqrt() / 2., 0.],
        [r / 2., r * 3f64.sqrt() / 6., r * (2f64 / 3.).sqrt()],
    ] {
        let other = p.locate(c, &ball)?;
        body = crate::solid_in::combine(&body, other, mechacad_kernel::Boolean::Common)?;
    }
    Ok(body)
}
/// The common part of four balls about the corners of a regular tetrahedron,
/// with some of its edges replaced by those of lemons about them.
pub fn meissner(p: Placement, s: f64, round: [[usize; 2]; 3]) -> mechacad_kernel::Build {
    use mechacad_kernel::{
        Boolean::{Cut, Union},
        ops::{Axis, Profile, Segment, extrude, revolve},
    };
    let h = s * 3f64.sqrt() / 2.;
    let corners = [
        [0., 0., 0.],
        [s, 0., 0.],
        [s / 2., h, 0.],
        [s / 2., h / 3., s * (2f64 / 3.).sqrt()],
    ];
    let minus = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    // Across an edge the four faces make this angle.
    let angle = (1f64 / 3.).acos();
    let mut frames = vec![];
    for [i, j] in round {
        let (a, b) = (corners[i], corners[j]);
        let middle = [0, 1, 2].map(|k| (a[k] + b[k]) / 2.);
        // Away from one of the other corners, and on towards the other one's.
        let rest: Vec<usize> = (0..4).filter(|k| ![i, j].contains(k)).collect();
        let [u, v] = [rest[0], rest[1]].map(|k| minus(middle, corners[k]).map(|x| x / h));
        let along = minus(b, a).map(|x| x / s);
        let normal = cross(u, along);
        let normal = if dot(normal, v) > 0. {
            normal.map(|x| -x)
        } else {
            normal
        };
        frames.push(p.at(middle)?.oriented(normal, u)?)
    }
    let mut body = reuleaux(p, s)?;
    for f in &frames {
        // The wedge as a prism along the edge, past both of its ends.
        let foot = f
            .at([0., -s / 2. - 1., 0.])?
            .oriented([0., 1., 0.], [1., 0., 0.])?;
        let (sin, cos) = angle.sin_cos();
        let far = 2. * s;
        let wedge = Profile::polygon(foot, &[[0., 0.], [far, 0.], [far * cos, far * sin]])?;
        let wedge = extrude(&wedge, [0., 0., s + 2.])?;
        body = crate::solid_in::combine(&body, &wedge, Cut)?;
    }
    for f in &frames {
        let half = Profile::new(
            *f,
            vec![
                Segment::conic(
                    [[0., -s / 2.], [s / 12f64.sqrt(), 0.], [0., s / 2.]],
                    0.75f64.sqrt(),
                ),
                Segment::line([0., s / 2.], [0., -s / 2.]),
            ],
        )?;
        let lemon = revolve(&half, Axis::Y, angle)?;
        body = crate::solid_in::combine(&body, &lemon, Union)?;
    }
    Ok(body)
}
