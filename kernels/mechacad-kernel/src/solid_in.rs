//! What several cases share. Every operation here starts from a finished solid.
use mechacad_kernel::{
    Build, Placement, Point, Refusal, Solid,
    ops::{BallSection, BoredStock, CircularStock, Join, Prismatic, Profile, Turned, relief},
};

/// A finished solid as a part whose faces and edges can be picked. It no longer
/// knows how it was made.
pub fn model(stock: Solid) -> Result<mechacad_kernel::ImportedSolid, Refusal> {
    match mechacad_kernel::ImportedSolid::try_from(&stock) {
        Ok(part) => Ok(part),
        // Parts of several shells are read from STEP.
        Err(_) => mechacad_kernel::read_step_bytes(&stock.step_part_bytes()?),
    }
}
fn grown(stock: Solid, d: f64, join: Join) -> Build {
    let body = model(stock)?.offset_with(d, join)?;
    body.validate()?;
    Ok(body)
}

pub trait Parallel: Sized {
    fn parallel(self, d: f64, join: Join) -> Build;
}
impl Parallel for Solid {
    fn parallel(self, d: f64, join: Join) -> Build {
        grown(self, d, join)
    }
}
macro_rules! rounded{
    ($($t:ty),*)=>{$(
        impl Parallel for $t{
            fn parallel(self,d:f64,join:Join)->Build{
                if join!=Join::Round{return Err(Refusal::Unsupported)}
                grown(self.solid()?,d,join)
            }
        }
    )*}
}
rounded!(Turned<'_>, BallSection, CircularStock);
impl Parallel for Prismatic<'_> {
    fn parallel(self, d: f64, join: Join) -> Build {
        grown(
            mechacad_kernel::ops::extrude(&self.profile()?, [0., 0., self.height])?,
            d,
            join,
        )
    }
}
impl Parallel for BoredStock {
    fn parallel(self, d: f64, join: Join) -> Build {
        if self.fillet != 0. {
            return Err(Refusal::Unsupported);
        }
        let [x, y, h] = self.size;
        let plate = Profile::rectangle(self.frame, [x / 2., y / 2.])?;
        let tool = Profile::disk(self.frame, self.radius)?;
        let floor = self.depth.map_or(0., |depth| h - depth);
        grown(relief(&plate, [0., h], &[(0, &tool, floor)])?, d, join)
    }
}
pub fn ellipse(axes: [f64; 2], frame: Placement, levels: [f64; 2], d: f64) -> Build {
    model(frame.elliptic_cylinder(axes, levels)?)?.offset(d)
}
pub fn pocket(outer: Prismatic<'_>, d: f64, cut: Option<(&[Point], Option<f64>)>) -> Build {
    let (inner, level) = cut.ok_or(Refusal::InvalidInput)?;
    let profile = |p: &[Point]| {
        if p.iter().all(|q| q[2] == 0.) {
            return Profile::polygon(
                outer.frame,
                &p.iter().map(|q| [q[0], q[1]]).collect::<Vec<_>>(),
            );
        }
        let &[[a, b, f], [x, c, g], [u, y, j], [v, w, k]] = p else {
            return Err(Refusal::Unsupported);
        };
        if [x, y, x, y, x, y, f, f, f] != [-a, -b, u, w, -v, -c, g, j, k] {
            return Err(Refusal::Unsupported);
        }
        Profile::rounded_rectangle(outer.frame, [x - f, y - f], f)
    };
    let source = relief(
        &profile(outer.corners)?,
        [0., outer.height],
        &[(0, &profile(inner)?, level.unwrap_or(0.))],
    )?;
    grown(source, d, Join::Round)
}

use mechacad_kernel::ops::{FaceSet, Opening, Path, sweep};
pub trait Wall: Sized {
    fn wall(self, d: f64, ends: &[Opening], join: Join) -> Build;
}
fn prismatic(source: &Prismatic<'_>) -> Build {
    mechacad_kernel::ops::extrude(&source.profile()?, [0., 0., source.height])
}
impl Wall for Solid {
    fn wall(self, d: f64, ends: &[Opening], join: Join) -> Build {
        let body = model(self)?;
        body.shell(d, FaceSet::openings(&body, ends)?, join)
    }
}
impl Wall for Prismatic<'_> {
    fn wall(self, d: f64, ends: &[Opening], join: Join) -> Build {
        prismatic(&self)?.wall(d, ends, join)
    }
}
impl Wall for Turned<'_> {
    fn wall(self, d: f64, ends: &[Opening], join: Join) -> Build {
        if join != Join::Round {
            return Err(Refusal::Unsupported);
        }
        self.solid()?.wall(d, ends, join)
    }
}
impl Wall for BallSection {
    fn wall(self, d: f64, ends: &[Opening], join: Join) -> Build {
        if join != Join::Round || !ends.is_empty() {
            return Err(Refusal::Unsupported);
        }
        self.solid()?.wall(d, ends, join)
    }
}
pub fn drilled_wall(source: Prismatic<'_>, c: [f64; 2], r: f64, d: f64, end: Opening) -> Build {
    let bore = Profile::disk_at(source.frame, c, r)?;
    let body = sweep(
        &source.profile()?,
        &[bore],
        Path::Line {
            length: source.height,
        },
    )?;
    let part = model(body)?;
    part.shell(d, FaceSet::openings(&part, &[end])?, Join::Round)
}
pub fn side_wall(
    source: Prismatic<'_>,
    d: f64,
    select: &dyn Fn([f64; 2], [f64; 2]) -> bool,
) -> Build {
    let body = model(prismatic(&source)?)?;
    body.shell(
        d,
        FaceSet::on_section(&body, |a, b, _| select(a, b))?,
        Join::Sharp,
    )
}

use mechacad_kernel::{Boolean, Operand, boolean};

pub fn combine<'a>(a: impl Into<Operand<'a>>, b: impl Into<Operand<'a>>, op: Boolean) -> Build {
    boolean(a, b, op)
}

use mechacad_kernel::ops::blend::{EdgeLaw, EdgeSet};

pub fn rails<'a>(
    frame: Placement,
    points: &[[f64; 2]],
    h: f64,
    edges: &[[f64; 2]],
    law: impl Into<EdgeLaw<'a>>,
) -> Build {
    let stock = mechacad_kernel::ops::extrude(&Profile::polygon(frame, points)?, [0., 0., h])?;
    let part = model(stock)?;
    part.fillet_edges(EdgeSet::through(&part, edges)?, law)
}

pub fn rim(
    frame: Placement,
    path: &[mechacad_kernel::ops::blend::Run],
    span: [f64; 2],
    region: mechacad_kernel::ops::blend::Region,
    widths: [f64; 2],
) -> Build {
    let stock = frame.extrude_chain(path, span, region)?;
    let (ends, radius): (&[Opening], _) = match widths {
        [0., r] => (&[Opening::Top], r),
        [r, 0.] => (&[Opening::Bottom], r),
        [r, t] if r == t => (&[Opening::Bottom, Opening::Top], r),
        _ => return Err(Refusal::Unsupported),
    };
    blend_ends(
        stock,
        ends,
        mechacad_kernel::ops::blend::Blend::Round { radius },
    )
}
pub fn blend_ends(
    stock: Solid,
    ends: &[Opening],
    law: mechacad_kernel::ops::blend::Blend,
) -> Build {
    use mechacad_kernel::ops::blend::Blend;
    let part = model(stock)?;
    let edges = EdgeSet::end_wires(&part, ends)?;
    match law {
        Blend::Distances { .. } | Blend::EqualSquared { .. } | Blend::DistanceAngle { .. } => {
            part.chamfer_edges(edges, law)
        }
        _ => part.fillet_edges(edges, law),
    }
}
pub fn convex(frame: Placement, points: &[[f64; 2]], h: f64, radius: f64) -> Build {
    let stock = mechacad_kernel::ops::extrude(&Profile::polygon(frame, points)?, [0., 0., h])?;
    let part = model(stock)?;
    part.fillet_edges(
        // The case is the union of all balls that fit.
        EdgeSet::outward_turns(&part)?.corner(mechacad_kernel::ops::blend::Corner::Rolling),
        mechacad_kernel::ops::blend::Blend::Round { radius },
    )
}

pub fn guide(
    frame: Placement,
    path: &mechacad_kernel::ops::blend::Guide,
    span: [f64; 2],
    region: mechacad_kernel::ops::blend::Region,
    law: mechacad_kernel::ops::blend::Blend,
) -> Build {
    let body = model(path.extrude(frame, span, region)?)?;
    let end = if matches!(region, mechacad_kernel::ops::blend::Region::Raised { .. }) {
        Opening::Bottom
    } else {
        Opening::Top
    };
    let part = body;
    part.fillet_edges(EdgeSet::end_wires(&part, &[end])?, law)
}

pub fn height(frame: Placement, [w, d]: [f64; 2], heights: [[f64; 4]; 4], r: f64) -> Build {
    let poles = heights
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(move |(j, z)| [i as f64 * w / 3., j as f64 * d / 3., *z, 1.])
        })
        .collect();
    let net = mechacad_kernel::nurbs::Net {
        degrees: [3, 3],
        columns: 4,
        poles,
        knots: None,
    };
    let part = model(frame.height_field(0., net)?)?;
    part.fillet_edges(
        EdgeSet::on_patch_boundary(&part, [0., -1., 0.]),
        mechacad_kernel::ops::blend::Blend::Round { radius: r },
    )
}
/// The curved edges at a height.
pub fn upper_arc(part: &mechacad_kernel::ImportedSolid, h: f64) -> EdgeSet<'_> {
    let level = |p: &[f64; 3]| (p[2] - h).abs() <= 1e-9 * h;
    EdgeSet::new(
        part.edges()
            .filter(|e| !e.is_line() && e.ends().iter().all(level)),
    )
}
pub fn half_round_bar(
    frame: Placement,
    r: f64,
    h: f64,
    select: impl for<'a> FnOnce(&'a mechacad_kernel::ImportedSolid) -> Result<EdgeSet<'a>, Refusal>,
    law: EdgeLaw<'_>,
) -> Build {
    use mechacad_kernel::ops::{Segment, extrude};
    let p = Profile::new(
        frame,
        vec![
            Segment::line([-r, 0.], [r, 0.]),
            Segment::circular_arc([0., 0.], [r, 0.], std::f64::consts::PI)?,
        ],
    )?;
    let part = model(extrude(&p, [0., 0., h])?)?;
    part.fillet_edges(select(&part)?, law)
}
pub fn lower(
    frame: Placement,
    path: &[mechacad_kernel::ops::blend::Run],
    levels: [f64; 2],
    region: mechacad_kernel::ops::blend::Region,
    radii: &[f64],
) -> Build {
    let stations = path
        .iter()
        .zip(radii)
        .map(|(run, &r)| (run.start, r))
        .collect::<Vec<_>>();
    let body = model(frame.extrude_chain(path, levels, region)?)?;
    let part = body;
    part.fillet_edges(
        EdgeSet::end_wires(&part, &[Opening::Bottom])?,
        EdgeLaw::Stations(&stations),
    )
}

pub fn corner(
    frame: Placement,
    [low, high]: [[f64; 2]; 2],
    vertex: Point,
    top: f64,
    radius: f64,
) -> Build {
    let local = Placement::IDENTITY;
    let full = local.block_between([low[0], low[1], 0.], [high[0], high[1], top])?;
    let tool = local.block_between(vertex, [high[0], high[1], top])?;
    let stock = boolean(&full, &tool, Boolean::Cut)?.placed(frame)?;
    let part = model(stock)?;
    part.fillet_edges(
        EdgeSet::at_vertex(&part, vertex),
        mechacad_kernel::ops::blend::Blend::Round { radius },
    )
}

pub use mechacad_kernel::boolean_general as general;
pub fn thicken(sheet: mechacad_kernel::ops::Sheet<'_>, range: [f64; 2], join: Join) -> Build {
    use mechacad_kernel::ops::Sheet;
    // This one is no face of a solid.
    if matches!(sheet, Sheet::Turned { .. }) {
        return sheet.thicken(range, join);
    }

    let body = model(sheet.support_solid()?)?;
    let selection = match sheet {
        Sheet::Faces { omit, .. } => FaceSet::except(&body, omit)?,
        Sheet::Plane { .. } => FaceSet::by_normal(&body, &[[0., 0., -1.]])?,
        Sheet::Cap { .. } | Sheet::Sphere { .. } => FaceSet::spherical(&body),
        Sheet::TorusHalf { inside, .. } => FaceSet::torus_band(&body, inside),
        Sheet::Revolved { .. } => FaceSet::lateral(&body),
        // Its generator is no more than a face there.
        Sheet::Turned { .. } => unreachable!("taken above"),
        Sheet::Quadratic {
            controls: [from, _, to],
            ..
        } => FaceSet::along_section(&body, from, to)?,
        Sheet::Folded { path, .. } => {
            let [[x, y, _], .., [u, v, _]] = path else {
                return Err(Refusal::InvalidInput);
            };
            FaceSet::along_section(&body, [*x, *y], [*u, *v])?
        }
    };
    body.thicken(selection, range, join)
}

pub fn delete_faces(
    stock: Solid,
    select: impl for<'a> FnOnce(
        &'a mechacad_kernel::ImportedSolid,
    ) -> Result<mechacad_kernel::FaceSet<'a>, Refusal>,
) -> Build {
    let body = model(stock)?;
    body.delete_faces(select(&body)?)
}
pub fn move_faces(
    stock: Solid,
    select: impl for<'a> FnOnce(
        &'a mechacad_kernel::ImportedSolid,
    ) -> Result<mechacad_kernel::FaceSet<'a>, Refusal>,
    motion: mechacad_kernel::ops::FaceMove,
) -> Build {
    let body = model(stock)?;
    body.move_faces(select(&body)?, motion)
}
