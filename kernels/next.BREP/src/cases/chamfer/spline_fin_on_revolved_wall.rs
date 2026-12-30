//! The annulus with its wall revolved on the "not-a-knot" spline, the spline-sided fin united with
//! it, and the fin's two root edges chamfered 0.05 on both faces.
use crate::solids::revolved_wall::finned_annulus;
use crate::Refusal;
use brep_kernel::{chamfer_edges_with_options, BrepSolid, ChamferOptions};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (solid, roots) = finned_annulus()?;
    Ok(chamfer_edges_with_options(&solid, &roots, None, 0.05, ChamferOptions::default(), None)?)
}
