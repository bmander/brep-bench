//! The spline-fin case specifies a straight sectional ruling with chord legs.
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    Err("cad-kernel's fitted flat uses distances to the opposite supports; this case requires a ruled chamfer with sectional chord legs".into())
}
