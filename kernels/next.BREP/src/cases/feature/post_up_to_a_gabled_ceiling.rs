//! The frame from (0, 0, 0) to (36, 20, 30) with an opening right through it along y, its section
//! the pentagon (x, z) = (4, 4), (32, 4), (32, 20), (20, 25), (4, 13); and a round post of radius 4
//! about (18, 10) on the opening's floor, reaching up to both slopes of its ceiling.
//!
//! The kernel's extrude up to a face ends on one face, and the post ends on two. So the post is a
//! cylinder from the floor to z = 27, above the ridge (z = 25) and inside the frame's top, joined to
//! the frame: what of it lies above the ceiling is the frame's already.
use crate::solids::boolean::{cut, union};
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let section = [(4.0, 4.0), (32.0, 4.0), (32.0, 20.0), (20.0, 25.0), (4.0, 13.0)];
    let opening = polygon(&section.map(|(x, z)| p(x, -1.0, z)))?;
    let opening = extrude_profile_brep(&opening, p(0.0, 1.0, 0.0), 22.0)?;
    let frame = cut(&make_box_brep(p(0.0, 0.0, 0.0), 36.0, 20.0, 30.0)?, &opening)?;
    let post = make_cylinder_brep(p(18.0, 10.0, 4.0), p(0.0, 0.0, 1.0), 4.0, 23.0)?;
    Ok(union(&frame, &post)?)
}
