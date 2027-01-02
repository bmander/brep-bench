{
    let [a, r, l] = [6., 2., 15.];
    use mechacad_kernel::ops::Motion;
    let ring = _input.torus(a, r)?;
    ring.swept(Motion::Translate([l, 0., 0.]))
}
