//! Two halves of a 10-cube presented with a gap between their facing planes, to be sewn into
//! one solid at a sewing tolerance of 1e-6: the block, or a refusal naming the gap.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::block;
use cad_kernel::sew::parts;
use cad_kernel::topo::Brep;

use crate::params::param;

pub fn build() -> Result<Brep, String> {
    let gap = param("gap", 5e-7);
    let left = block([0.0, 0.0, 0.0], [5.0 - gap / 2.0, 10.0, 10.0])?;
    let right = block([5.0 + gap / 2.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let body = combined(&left, &right, Op::Union, 1e-6)
        .map_err(|e| format!("the halves are {gap} apart and did not sew: {e}"))?;
    let solids = parts(&body).len();
    if solids != 1 {
        return Err(format!("the halves are {gap} apart and did not sew: {solids} solids, not one"));
    }
    Ok(body)
}
