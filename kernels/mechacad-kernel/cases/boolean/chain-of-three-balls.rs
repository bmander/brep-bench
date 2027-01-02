{
    let [r, q, u, x, y, z] = dimensions("sphere-chain", [5., 4., 3., 7., 3., 4.])?;
    use mechacad_kernel::{Boolean, ops};
    let a = _input.sphere(r)?;
    let b = ops::sphere(q)?;
    let c = ops::sphere(u)?;
    let pair = crate::solid_in::combine(
        &a,
        _input.locate([x, 0., 0.], &b)?,
        Boolean::Union,
    )?;
    crate::solid_in::combine(
        &pair,
        _input.locate([x + y, z, 0.], &c)?,
        Boolean::Union,
    )
}
