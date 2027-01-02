{
    let [major, minor, travel] = parameters("torus-slid", [("major", 10.), ("minor", 3.), ("travel", 24.)])?;
    _input.torus(major, minor)?.swept(mechacad_kernel::ops::Motion::Translate([travel, 0., 0.]))
}
