{
    let [x, y, z, u, v, w, p, q, t] = dimensions(
        "cross-wrap",
        [10., 6., 4., 1e-7, 2e-7, 1e-5, 1e-6, 1e-8, 5e-8],
    )?;
    use mechacad_kernel::Boolean;
    let a = _input.block_between([0.; 3], [x, y, z])?;
    let b = _input.block_between([-u, v, -w], [x + p, y - q, z + t])?;
    crate::solid_in::combine(&a, &b, Boolean::Union)
}
