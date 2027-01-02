{
    let [x, y, z] = dimensions("half-ellipsoid", [6., 4., 3.])?;
    use mechacad_kernel::{Boolean, boolean};
    let stock = _input.ellipsoid([x, y, z])?;
    boolean(
        &stock,
        _input.half_space([0.; 3], [0., 0., -1.])?,
        Boolean::Common,
    )
}
