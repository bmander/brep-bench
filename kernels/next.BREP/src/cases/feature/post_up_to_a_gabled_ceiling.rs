//! The frame from (0, 0, 0) to (36, 20, 30) with an opening right through it along y, its section
//! the pentagon (x, z) = (4, 4), (32, 4), (32, 20), (20, 25), (4, 13); and a round post of radius 4
//! about (18, 10) on the opening's floor, reaching up to both slopes of its ceiling.
//!
//! The post is the kernel's extrude up to faces (`extrude_profile_up_to_faces`): the circle on the
//! floor slid up until it meets the ceiling's two slopes, each picked by a point on it, and ending
//! on both; it is joined to the frame.
use crate::solids::boolean::{cut, union};
use crate::solids::shell::face_at;
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{
    extrude_profile_brep, extrude_profile_up_to_faces, make_box_brep, make_circle, BrepSolid,
};

pub fn build() -> Result<BrepSolid, Refusal> {
    let section = [(4.0, 4.0), (32.0, 4.0), (32.0, 20.0), (20.0, 25.0), (4.0, 13.0)];
    let opening = polygon(&section.map(|(x, z)| p(x, -1.0, z)))?;
    let opening = extrude_profile_brep(&opening, p(0.0, 1.0, 0.0), 22.0)?;
    let frame = cut(&make_box_brep(p(0.0, 0.0, 0.0), 36.0, 20.0, 30.0)?, &opening)?;
    let slopes = [face_at(&frame, p(12.0, 5.0, 19.0))?, face_at(&frame, p(26.0, 5.0, 22.5))?];
    let foot = make_circle(p(18.0, 10.0, 4.0), p(0.0, 0.0, 1.0), 4.0)?;
    let post = extrude_profile_up_to_faces(&[foot], p(0.0, 0.0, 1.0), &frame, &slopes)?;
    Ok(union(&frame, &post)?)
}
