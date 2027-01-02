//! Crossing bores and pipes, and the shells of them.
use mechacad_kernel::{Boolean, Build, FaceSet, Placement, Point, Solid, ops::Join};

/// A cylinder along one axis through a place.
pub fn rod(p: Placement, axis: usize, at: Point, r: f64, levels: [f64; 2]) -> Build {
    let unit = |k: usize| std::array::from_fn(|i| if i == k % 3 { 1. } else { 0. });
    (p.at(at)?.in_axes(unit(axis + 1), unit(axis + 2))?).cylinder_between(r, levels[0], levels[1])
}
/// A cube about the origin with bores right through it.
pub fn bored(p: Placement, half: f64, r: f64, bores: &[(Point, usize)]) -> Build {
    let mut stock = p.block_between([-half; 3], [half; 3])?;
    for &(at, axis) in bores {
        let drill = rod(p, axis, at, r, [-half - 1., half + 1.])?;
        stock = crate::solid_in::combine(&stock, &drill, Boolean::Cut)?
    }
    Ok(stock)
}
/// Hollow it to a wall, without the flat faces that look these ways.
pub fn shelled(stock: Solid, wall: f64, open: &[Point]) -> Build {
    let part = crate::solid_in::model(stock)?;
    part.shell(-wall, FaceSet::by_normal(&part, open)?, Join::Sharp)
}
