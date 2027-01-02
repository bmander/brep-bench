use mechacad_kernel::{
    Build, Placement,
    ops::{Profile, Uv, extrude_drafted},
};

/// A block on a rectangle of the given half sides, its sides leaning in.
pub fn tapered(p: Placement, half: Uv, height: f64, degrees: f64) -> Build {
    let foot = Profile::rectangle(p, half)?;
    extrude_drafted(&foot, &[], height, degrees.to_radians())
}
