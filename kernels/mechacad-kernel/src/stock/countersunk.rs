use mechacad_kernel::{
    Boolean, Build, Placement,
    ops::{Axis, Profile, revolve},
};

/// A plate with a countersunk hole about z.
pub fn countersunk(p: Placement, half: f64) -> Build {
    let plate = p.block_between([-half, -half, 0.], [half, half, 10.])?;
    let side = p.oriented([0., -1., 0.], [1., 0., 0.])?;
    let hole = Profile::polygon(
        side,
        &[[0., -1.], [4., -1.], [4., 6.], [9., 11.], [0., 11.]],
    )?;
    let tool = revolve(&hole, Axis::Y, std::f64::consts::TAU)?;
    crate::solid_in::combine(&plate, &tool, Boolean::Cut)
}
