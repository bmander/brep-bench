{
    let [r, angle, l] = parameters("crossed-rods", [("radius", 5.), ("angle", 90.), ("length", 30.)])?;
    let [s, c] = crate::pick::degrees(angle);
    let z = [0., 0., 1.];
    let first = _input.oriented([1., 0., 0.], z)?.cylinder_between(r, -l / 2., l / 2.)?;
    let second = _input.oriented([c, s, 0.], z)?.cylinder_between(r, -l / 2., l / 2.)?;
    crate::solid_in::combine(&first, &second, mechacad_kernel::Boolean::Common)
}
