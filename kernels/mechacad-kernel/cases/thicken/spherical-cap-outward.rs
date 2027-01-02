{
    use mechacad_kernel::ops::{Join, Sheet};
    let [r, angle, d] = parameters("cap-outward", [
        ("radius", 10.), ("half_angle", 53.13010235415598), ("thickness", 2.),
    ])?;
    let cap = Sheet::Cap { frame: _input, radius: r, level: r * crate::pick::degrees(angle)[1] };
    crate::solid_in::thicken(cap, [0., d], Join::Round)
}
