//! An orthogonal cross of two cylinders, shelled inward and open at all four ends.
use crate::cases::boolean::steinmetz_union;
use crate::solids::p;
use crate::solids::shell::shell;
use crate::Refusal;
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    let cross = steinmetz_union::build()?;
    let ends = [
        p(15.0, 0.0, 0.0),
        p(-15.0, 0.0, 0.0),
        p(0.0, 15.0, 0.0),
        p(0.0, -15.0, 0.0),
    ];
    shell(&cross, &ends, 1.0)
}
