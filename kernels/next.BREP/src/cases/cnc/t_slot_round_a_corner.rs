//! The plate from (0, 0, −20) to (100, 80, 0), less everything a T-slot mill passes through: its
//! head of radius 8 up to 5 above its tip and its neck of radius 4 from there up to 30 above it,
//! the tip run straight from (−15, 50, −12) to (60, 50, −12) and on to (60, −15, −12), clear of the
//! plate at both ends.
//!
//! The kernel's sweep of a solid takes no slide of a solid of revolution with a flat shoulder. What
//! two solids joined pass through is what each does, so the head and the neck, a cylinder each, are
//! run through the program on their own (`solids::cnc`: every move the kernel's sweep of the
//! cylinder slid along it) and all of it is cut from the plate.
use crate::solids::cnc::{cut, Cutter, Program};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let plate = make_box_brep(p(0.0, 0.0, -20.0), 100.0, 80.0, 20.0)?;
    let mut programs = Vec::new();
    for (part, foot) in [(Cutter::flat(8.0, 5.0), -12.0), (Cutter::flat(4.0, 25.0), -7.0)] {
        let mut program = Program::new(part, p(-15.0, 50.0, foot), 0.0);
        program.line(p(60.0, 50.0, foot))?.line(p(60.0, -15.0, foot))?;
        programs.push(program);
    }
    cut(plate, programs)
}
