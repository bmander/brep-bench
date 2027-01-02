//! The same ten faces as `two_halves_with_a_gap`, sewn by the same call at the same tolerance, the
//! halves 2.5e-6 apart. What the sewing answers is the case's answer: the kernel refuses by name where
//! edges are left open (`sheets_open`), which the runner says as `declined`.
use super::two_halves_with_a_gap::sew_halves;
use crate::Refusal;
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    sew_halves(0.0000025)
}
