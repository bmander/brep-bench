//! The stepped block, the polygon (x, z) = (0, 0), (40, 0), (40, 10), (20, 10), (20, 20), (0, 20) in
//! the plane y = 0 extruded along +y to y = 30, less a hole of radius 5 about the line through
//! (20, 15, 14), a point of the step's riser, that leans 30° from the z direction toward +x. The
//! drill is a cylinder about that line running 30 either way from the point, past the floor and past
//! the upper tread.
use crate::solids::boolean::{cut, leaning};
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let section = [(0.0, 0.0), (40.0, 0.0), (40.0, 10.0), (20.0, 10.0), (20.0, 20.0), (0.0, 20.0)];
    let block = extrude_profile_brep(&polygon(&section.map(|(x, z)| p(x, 0.0, z)))?, p(0.0, 1.0, 0.0), 30.0)?;
    let axis = leaning(30.0, 0.0);
    let drill = make_cylinder_brep(p(20.0, 15.0, 14.0).sub(axis.scale(30.0)), axis, 5.0, 60.0)?;
    Ok(cut(&block, &drill)?)
}
