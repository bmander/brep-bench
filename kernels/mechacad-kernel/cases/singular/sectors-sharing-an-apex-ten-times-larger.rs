{
    let [r] = dimensions("crossing-sectors", [100.])?;
    use mechacad_kernel::{Boolean, Placement};

    let p = Placement::IDENTITY;
    let cone = p.frustum(0., r, r)?;
    let ball = p.sphere(r)?;
    let sector = crate::solid_in::combine(&cone, &ball, Boolean::Common)?;
    let rotated = sector
        .clone()
        .placed(p.oriented([3f64.sqrt(), 0., 1.], [0., 1., 0.])?)?;
    crate::solid_in::combine(
        _input.member(&sector),
        _input.member(&rotated),
        Boolean::Common,
    )
}
