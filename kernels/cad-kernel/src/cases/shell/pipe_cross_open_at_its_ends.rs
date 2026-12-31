//! Two cylinders of radius 5 and length 30 crossing along the x and y axes, united and shelled inward
//! to a wall 1 thick, open at their four ends, the moved sides extended until they meet.
use crate::sketch::faces_through;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let bar = |along| prism(&disc([0.; 3], along, 5.), -15., 15.);
    let cross = combined(&bar([1., 0., 0.])?, &bar([0., 1., 0.])?, Op::Union, 0.)?;
    let ends = faces_through(&cross, &[[15., 0., 0.], [-15., 0., 0.], [0., 15., 0.], [0., -15., 0.]])?;
    Ok(shelled(&cross, &ends, 1., Side::In, Join::Sharp)?)
}
