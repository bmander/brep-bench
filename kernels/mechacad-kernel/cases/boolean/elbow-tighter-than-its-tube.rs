{
    let [r, c, h] = dimensions("joined-elbow", [20., 18., 40.])?;
    use mechacad_kernel::ops::{CircularPath, sweep_disk};
    let plane = _input.in_axes([0., 0., 1.], [1., 0., 0.])?;
    let spine = CircularPath {
        plane,
        radius: c,
        half_tangent: 1.,
        leads: [h, 0.],
    };
    let bend = sweep_disk(&spine, r)?;
    let end = plane.in_axes([0., 1., 0.], [0., 0., -1.])?;
    let leg = end.cylinder(r, h)?;
    crate::solid_in::general(
        &bend,
        end.locate([c, 0., 0.], &leg)?,
        mechacad_kernel::Boolean::Union,
    )
}
