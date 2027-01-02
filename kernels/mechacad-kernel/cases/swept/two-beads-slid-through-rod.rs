{
    let [r, h, a, b, d, e, x, z, length] =
        dimensions("slid-beads", [5., 20., 6., 2., 1.5, 1.5, 11.5, 9., 40.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.cylinder(r, h)?;
    let first = Placement::IDENTITY.torus(a, b)?;
    let second = Placement::new([0., 0., d], [1., 0., 0.], [0., 1., 0.])?.torus(a, e)?;
    let pose = Placement::new([x, 0., -z], [1., 0., 0.], [0., 0., -1.])?;
    let tool = boolean(&first, &second, Boolean::Union)?.placed(pose)?;
    let path = Motion::Translate([0., 0., length]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&path)),
        Boolean::Cut,
    )
}
