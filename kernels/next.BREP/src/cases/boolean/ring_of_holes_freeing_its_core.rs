//! The disk of radius 30 from z = 0 to z = 5, less six round holes of radius 10 straight through
//! it, their axes on the circle of radius 16 about the z axis, 60° apart from (16, 0) on. The holes
//! are cut one after another, each by a cylinder running from 1 below the disk to 1 above it; the
//! last closes the ring they make and parts the disk in two, the ring and its core.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let z = p(0.0, 0.0, 1.0);
    let mut disk = make_cylinder_brep(p(0.0, 0.0, 0.0), z, 30.0, 5.0)?;
    for k in 0..6 {
        let (s, c) = (60.0 * k as f64).to_radians().sin_cos();
        disk = cut(&disk, &make_cylinder_brep(p(16.0 * c, 16.0 * s, -1.0), z, 10.0, 7.0)?)?;
    }
    Ok(disk)
}
