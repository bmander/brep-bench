{
    let [r, q] = dimensions("octant-round", [8., 2.])?;
    use mechacad_kernel::{Boolean, ops::blend::{EdgeLaw, EdgeSet}};
    let wall = crate::solid_in::combine(&_input.sphere(r)?, &_input.sphere(q)?, Boolean::Cut)?;
    let octant = crate::solid_in::combine(&wall, &_input.block(r + 1., r + 1., r + 1.)?, Boolean::Common)?;
    let part = crate::solid_in::model(octant)?;
    let edge = part.edges().filter(|e| e.is_line() && e.ends().iter().all(|p| p[0] == 0. && p[1] == 0.));
    // The ball touches both planes where z is its center's.
    let radius = |z: f64| z * std::f64::consts::FRAC_1_SQRT_2;
    part.fillet_edges(EdgeSet::new(edge), EdgeLaw::Rolling([radius(q), radius(r)]))
}
