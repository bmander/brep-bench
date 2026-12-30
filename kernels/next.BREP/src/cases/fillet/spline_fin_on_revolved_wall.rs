//! The annulus with its wall revolved on the "not-a-knot" spline, the spline-sided fin united with
//! it, and the fin's two root edges rounded to 0.05.
use crate::solids::revolved_wall::finned_annulus;
use crate::Refusal;
use brep_kernel::{fillet_edges, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (solid, roots) = finned_annulus()?;
    Ok(fillet_edges(&solid, &roots, None, 0.05, false, None)?)
}
