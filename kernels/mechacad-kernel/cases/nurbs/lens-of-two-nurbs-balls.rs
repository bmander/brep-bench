{
    let [r, q, d] = dimensions("balls-common", [5., 5., 6.])?;
    use mechacad_kernel::{Boolean, boolean};
    let a = _input.ellipsoid([r; 3])?;
    let b = _input.ellipsoid([q; 3])?;
    boolean(
        _input.locate([-d / 2., 0., 0.], &a)?,
        _input.locate([d / 2., 0., 0.], &b)?,
        Boolean::Common,
    )
}
