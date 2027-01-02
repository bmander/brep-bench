{
    let [a, hollow, r, lean] = dimensions("void-vent", [20., 13., 5., 30.])?;
    use mechacad_kernel::Boolean;
    let cube = _input.block_between([-a; 3], [a; 3])?;
    let cube = crate::solid_in::combine(&cube, &_input.sphere(hollow)?, Boolean::Cut)?;
    // From inside the void out past the top.
    let [sin, cos] = crate::pick::degrees(lean);
    let axis = _input.oriented([sin, 0., cos], [0., 1., 0.])?;
    let vent = axis.cylinder(r, 1.5 * a)?;
    crate::solid_in::combine(&cube, &vent, Boolean::Cut)
}
