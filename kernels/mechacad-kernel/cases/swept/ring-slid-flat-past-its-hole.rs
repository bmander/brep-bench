{
    let [a, r, l] = dimensions("slid-ring", [6., 2., 15.])?;
    use mechacad_kernel::ops::Motion;
    let ring = _input.torus(a, r)?;
    ring.swept(Motion::Translate([l, 0., 0.]))
}
