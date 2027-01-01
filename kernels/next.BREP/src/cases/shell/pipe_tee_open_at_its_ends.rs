//! A tee of two unequal cylinders, shelled inward and open at all three ends.
use crate::solids::boolean::union;
use crate::solids::p;
use crate::solids::shell::shell;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let run = make_cylinder_brep(p(-15.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 5.0, 30.0)?;
    let branch = make_cylinder_brep(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 3.0, 15.0)?;
    let tee = union(&run, &branch)?;
    let ends = [p(15.0, 0.0, 0.0), p(-15.0, 0.0, 0.0), p(0.0, 0.0, 15.0)];
    shell(&tee, &ends, 1.0)
}
