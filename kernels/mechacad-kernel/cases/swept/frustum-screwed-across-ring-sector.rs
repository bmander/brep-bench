{
    let [c0, w0, z0, sector, start, sweep, r, q, h, depth, pitch] = dimensions(
        "sector-taper",
        [10., 2., 1., 60., 140., 140., 0.4, 1., 2., 0.6, 2.],
    )?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blank = Profile::polygon(
        plane,
        &[[c0 - w0, -z0], [c0 + w0, -z0], [c0 + w0, z0], [c0 - w0, z0]],
    )?;
    let stock = revolve(&blank, Axis::Y, sector.to_radians())?;
    let pose = Placement::new([c0, 0., -depth], [1., 0., 0.], [0., 1., 0.])?;
    let tool = pose.frustum(r, q, h)?;
    let motion = Motion::Screw {
        rise: [pitch, 0.],
        turns: [-start / 360., sweep / 360.],
    };
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}
