//! A cube bored along all three axes, hollowed inward to leave eight separate cavities.
use crate::solids::shell::axially_bored_cube;
use crate::Refusal;
use brep_kernel::{offset_shell_closed, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let body = axially_bored_cube(true)?;
    Ok(offset_shell_closed(&body, 1.75)?.solid)
}
