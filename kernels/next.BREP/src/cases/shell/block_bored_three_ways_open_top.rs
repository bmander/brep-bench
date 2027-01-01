//! A cube bored along all three axes, shelled inward with the positive-z face open.
use crate::solids::p;
use crate::solids::shell::{axially_bored_cube, shell};
use crate::Refusal;
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    let body = axially_bored_cube(true)?;
    shell(&body, &[p(4.0, 4.0, 5.0)], 1.0)
}
