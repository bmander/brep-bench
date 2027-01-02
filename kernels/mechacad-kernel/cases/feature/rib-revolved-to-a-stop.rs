{
    let [r, h, c, z, s, a, b] = dimensions("radial-rib", [10., 10., 20., 4., 25., 120., 15.])?;
    let blank = _input.radial_steps(
        r,
        h,
        &[[a.to_radians(), r, h], [(a + b).to_radians(), s, h]],
    )?;
    crate::solid_in::model(blank)?.revolve_to_wall(c, z)
}
