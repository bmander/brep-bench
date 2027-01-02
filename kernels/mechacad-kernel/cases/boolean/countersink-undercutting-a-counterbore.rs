{
    let [r, z, b, a, lip, d, e] =
        dimensions("undercut-hole", [100., 20., 60., 3.5, 0.5, 15., 59.9])?;
    use mechacad_kernel::{
        Boolean,
        ops::{Axis, Profile, revolve},
    };
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let turn = |points: &[[f64; 2]]| {
        revolve(
            &Profile::polygon(plane, points)?,
            Axis::Y,
            std::f64::consts::TAU,
        )
    };
    let stock = turn(&[[0., -z], [r, -z], [r, z], [b, z], [b, 0.], [0., 0.]])?;
    let tool = turn(&[[0., -d], [a, -d], [a, -lip], [a + lip, 0.], [0., 0.]])?;
    crate::solid_in::combine(
        &stock,
        _input.locate([e, 0., 0.], &tool)?,
        Boolean::Cut,
    )
}
