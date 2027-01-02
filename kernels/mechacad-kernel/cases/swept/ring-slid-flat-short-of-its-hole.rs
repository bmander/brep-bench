{
    let [a, r, l] = dimensions("slid-ring", [6., 2., 6.])?;
    let ring = _input.torus(a, r)?;
    ring.swept(mechacad_kernel::ops::Motion::Translate([l, 0., 0.]))
}
