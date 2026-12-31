//! A cylinder of radius 5 along the x axis from x = −15 to 15 and one of radius 3 up the z axis to
//! z = 15, united and shelled inward to a wall 1 thick, open at their three ends, the moved sides
//! extended until they meet.
use crate::sketch::faces_through;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let run = prism(&disc([0.; 3], [1., 0., 0.], 5.), -15., 15.)?;
    let branch = prism(&disc([0.; 3], [0., 0., 1.], 3.), 0., 15.)?;
    let tee = combined(&run, &branch, Op::Union, 0.)?;
    let ends = faces_through(&tee, &[[15., 0., 0.], [-15., 0., 0.], [0., 0., 15.]])?;
    Ok(shelled(&tee, &ends, 1., Side::In, Join::Sharp)?)
}
