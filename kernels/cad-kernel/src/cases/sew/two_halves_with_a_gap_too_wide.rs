//! Try the same native sewing at the same tolerance, across a wider gap.
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    super::two_halves_with_a_gap::sew_halves(2.5e-6)
}
