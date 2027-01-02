{
    let [r, q, d, z] = dimensions("ball-cutter", [10., 0.8, 10.4, 5.501])?;
    use mechacad_kernel::Boolean;

    let rho = (d * d - z * z).sqrt();
    let a = _input.sphere(r)?;
    let local = mechacad_kernel::ops::sphere(q)?;
    let b = _input
        .at([-0.5 * rho, 0.5 * 3f64.sqrt() * rho, z])?
        .instance(&local);
    crate::solid_in::combine(&a, b, Boolean::Cut)
}
