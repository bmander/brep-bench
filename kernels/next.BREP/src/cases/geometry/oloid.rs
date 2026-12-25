//! The hull of two radius-10 circles in perpendicular planes, each through the other's centre.
//! The ends of each ruling must share a supporting plane, which a loft at equal parameters misses:
//! the kernel's `make_oloid_brep` pairs them so, with the first circle in xy about the origin and
//! the second in xz about (10, 0, 0).
use crate::Refusal;
use brep_kernel::{make_oloid_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(make_oloid_brep(10.0)?.solid)
}
