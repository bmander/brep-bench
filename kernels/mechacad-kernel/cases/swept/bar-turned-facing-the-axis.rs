{
    let [d, w, h, span, tilt, a, b, c0, travel] =
        dimensions("turned-wall", [10., 2., 1., 60., 20., 2., 3., 3., 140.])?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blank = Profile::polygon(plane, &[[d - w, -h], [d + w, -h], [d + w, h], [d - w, h]])?;
    let stock = revolve(&blank, Axis::Y, span.to_radians())?;
    let (s, c) = tilt.to_radians().sin_cos();
    let base = Placement::new([d, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    let frame = base.oriented([s, 0., c], [c, 0., -s])?;
    let tool = frame.block_between([0., -a, -b], [c0, a, b])?;
    let motion = Motion::TurnInterval([-travel.to_radians(), travel.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}
