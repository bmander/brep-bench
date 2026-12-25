//! The block from (−10, −10, −10) to (40, 40, 0), less everything a bull-nose mill passes through
//! as its upright axis slides from (0, 0) to (20, 0), turns a quarter turn about the upright line
//! through (20, 10) to (30, 10), and slides on to (30, 30). The mill, about its axis: a flat bottom
//! of radius 1.5 at z = −1.5, a quarter torus of tube radius 0.5 about the circle of radius 1.5 at
//! z = −1, and a side of radius 2 up to z = 5.
//!
//! Each piece of the path is the kernel's sweep of the mill along it (`solids::cnc`), and all of it
//! is cut from the block.
use crate::solids::cnc::{cut, Cutter, Program};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(-10.0, -10.0, -10.0), 50.0, 50.0, 10.0)?;
    let mut mill = Program::new(Cutter::bull(2.0, 0.5, 6.5), p(0.0, 0.0, -1.5), 0.0);
    mill.line(p(20.0, 0.0, -1.5))?.arc([20.0, 10.0], p(30.0, 10.0, -1.5), true)?.line(p(30.0, 30.0, -1.5))?;
    cut(block, vec![mill])
}
