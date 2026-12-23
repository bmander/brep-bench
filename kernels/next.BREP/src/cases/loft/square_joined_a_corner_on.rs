//! A ruled loft from the square −10 ≤ x, y ≤ 10 at z = 0 to the same square at z = 20, each corner
//! joined to the next one round. A two-section loft rails the k-th curve of one section to the k-th
//! of the other, so the upper square is given from the corner after the one the lower starts at.
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{loft_profile_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let corner = |k: usize, z: f64| {
        let (x, y) = [(10.0, -10.0), (10.0, 10.0), (-10.0, 10.0), (-10.0, -10.0)][k % 4];
        p(x, y, z)
    };
    let lower = polygon(&[0, 1, 2, 3].map(|k| corner(k, 0.0)))?;
    let upper = polygon(&[0, 1, 2, 3].map(|k| corner(k + 1, 20.0)))?;
    Ok(loft_profile_brep(&[lower, upper])?)
}
