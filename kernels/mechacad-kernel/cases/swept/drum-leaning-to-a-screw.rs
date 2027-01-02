{
    let [a, w, h, span, start, end, x, tilt, r, t, p] = dimensions(
        "oblique-screw",
        [8., 4., 1., 60., 140., 140., 10., 25., 0.8, 1.5, 1.],
    )?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blank = Profile::polygon(plane, &[[a, -h], [a + w, -h], [a + w, h], [a, h]])?;
    let stock = revolve(&blank, Axis::Y, span.to_radians())?;
    let pose = {
        let (s, c) = tilt.to_radians().sin_cos();
        Placement::from_plane([x, 0., 0.], [0., s, c], [1., 0., 0.])?
    };
    let tool = pose.cylinder_between(r, -t, t)?;
    let motion = Motion::Screw {
        rise: [p, 0.],
        turns: [-start / 360., end / 360.],
    };
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}
