{
    use mechacad_kernel::{Boolean, FaceSet, ops::FaceMove, ssi::Surface};
    let [out] = drawn([("breakout", 1.)])?;
    let [step] = parameters("bore-moved", [("step", 1.)])?;
    let disk = _input.cylinder(10., 6.)?;
    let bore = mechacad_kernel::ops::cylinder_between(4., -1., 7.)?;
    let bore = _input.locate([4., 0., 0.], &bore)?;
    let disk = crate::solid_in::combine(&disk, bore, Boolean::Cut)?;
    let part = crate::solid_in::model(disk)?;
    let wall = part
        .faces()
        .filter(|f| matches!(f.surface(), Some(Surface::Cylinder { radius, .. }) if radius < 5.));
    part.move_faces(FaceSet::new(wall), FaceMove::Translate([2. + (2. * out - 1.) * step, 0.]))
}
