//! The cube from −20 to 20 with the ball of radius 13 about the origin taken out of it, and a vent
//! of radius 5 drilled from its top into that void along the line through the origin leaning 30°
//! from the z direction toward +x. The drill is a cylinder on that line with its flat end at the
//! origin, inside the void, running out past the top: it comes out into the void and never reaches
//! the void's far side.
use crate::solids::boolean::{cut, leaning};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_cylinder_brep, make_sphere_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let o = p(0.0, 0.0, 0.0);
    let block = make_box_brep(p(-20.0, -20.0, -20.0), 40.0, 40.0, 40.0)?;
    let hollow = cut(&block, &make_sphere_brep(o, 13.0, p(0.0, 0.0, 1.0))?)?;
    Ok(cut(&hollow, &make_cylinder_brep(o, leaning(30.0, 0.0), 5.0, 40.0)?)?)
}
