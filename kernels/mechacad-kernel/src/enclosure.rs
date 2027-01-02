//! The sheet metal enclosure of NIST's CTC-03, in inches and in millimetres: its plates and bends from
//! a drawing's dimensions, and the outlines and slots they are cut to.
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
