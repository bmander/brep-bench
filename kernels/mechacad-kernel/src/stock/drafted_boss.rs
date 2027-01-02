use mechacad_kernel::{
    Boolean, Build, Placement,
    ops::{Profile, extrude_drafted},
};

/// A plate with a boss whose sides lean and whose corners are rounded.
pub fn drafted_boss(p: Placement, [a, b, r, high, lean]: [f64; 5]) -> Build {
    let plate = p.block_between([-30., -25., 0.], [30., 25., 5.])?;
    let foot = Profile::rounded_rectangle(p.at([0., 0., 5.])?, [a, b], r)?;
    let boss = extrude_drafted(&foot, &[], high, lean.to_radians())?;
    // The union may take over the frame of a face, and edges are picked by height.
    crate::solid_in::combine(&plate, &boss, Boolean::Union)?.seen_from(p)
}
