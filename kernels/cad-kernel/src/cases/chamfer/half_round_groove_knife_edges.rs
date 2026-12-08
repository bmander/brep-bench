//! A block from the origin to (10, 10, 30) grooved along y by the cylinder of radius 5 about the
//! line x = 5, z = 30: the groove takes the whole top and meets each side wall tangentially, two
//! knife edges, each chamfered 3 on both faces, measured in a straight line from the edge.
//!
//! The block is a prism along y, so it is built as one: its section, a region of the (x, z) plane,
//! chamfered at its two cusps by `corners::chamfer`, whose `Leg::FromEdge` is a straight chord from
//! the corner, and carried 10 along y. (`flat_along`, the chamfer of a solid's edge, measures each
//! leg from the other face's surface, which at a knife edge is not the chord the case asks for, and
//! refuses a knife edge.)
use cad_kernel::build::prism;
use cad_kernel::corners::{chamfer, Leg};
use cad_kernel::planar::{Region, Seg, Step};
use cad_kernel::recipe::region_profile;
use cad_kernel::topo::Brep;
use std::f64::consts::PI;

const WIDTH: f64 = 10.;
const DEPTH: f64 = 10.;
const HEIGHT: f64 = 30.;
const DISTANCE: f64 = 3.;

// the faces of the section, by tag (0 is none)
const BOTTOM: u32 = 1;
const WALL: u32 = 2;
const GROOVE: u32 = 3;
const CHAMFER: u32 = 4;

pub fn build() -> Result<Brep, String> {
    // the section, counter-clockwise: the bottom, the wall at x = 10, the groove's half circle down
    // and over to x = 0, where it meets that wall tangentially, and down the wall
    let r = WIDTH / 2.;
    let step = |seg, tag| Step { seg, chart: None, tag };
    let section = Region::new(vec![vec![
        step(Seg::Line { a: [0., 0.], b: [WIDTH, 0.] }, BOTTOM),
        step(Seg::Line { a: [WIDTH, 0.], b: [WIDTH, HEIGHT] }, WALL),
        step(Seg::Arc { c: [r, HEIGHT], r, a0: 0., sweep: -PI }, GROOVE),
        step(Seg::Line { a: [0., HEIGHT], b: [0., 0.] }, WALL),
    ]]);
    // each knife edge, a cusp between a wall and the groove, cut by the chord between the points 3
    // from it on each
    let cut = chamfer(&section, &[WALL], &[GROOVE], [Leg::FromEdge(DISTANCE), Leg::FromEdge(DISTANCE)],
                      CHAMFER)?;
    // back into the plane of x and z, facing -y, and carried from y = 0 to 10
    let name = |t: u32| ["", "bottom", "wall", "groove", "chamfer"][t as usize].to_string();
    let profile = region_profile(&cut, [0., 0., 0.], [1., 0., 0.], [0., 0., 1.], &name);
    Ok(prism(&profile, -DEPTH, 0.)?)
}
