//! The box of sides 12, 8 and 5 centred on the origin, grown by the spheroid of semiaxes 3, 3 and 2.
//! Stretched by 3/2 along z the spheroid is the ball of radius 3 and the box is 7.5 high, and a sum of
//! sets stretches as they do: so the kernel's parallel body of that box at 3, pressed back by 2/3
//! along z, an affine map it applies exactly.
use crate::solids::geometry::stretch;
use crate::solids::offset::parallel;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, transform_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let tall = make_box_brep(p(-6.0, -4.0, -3.75), 12.0, 8.0, 7.5)?;
    Ok(transform_brep(&parallel(&tall, 3.0)?, stretch(1.0, 1.0, 2.0 / 3.0)?, false)?)
}
