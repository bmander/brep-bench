{
    use mechacad_kernel::Boolean::{Cut, Union};
    let [connected] = drawn([("connected", 1.)])?;
    let [step] = parameters("ball-bores", [("step", 0.01)])?;
    let g = 8. + (1. - 2. * connected) * step;
    let mut block = _input.block_between([-20., -15., -15.], [20., 15., 15.])?;
    for (x, up) in [(-3., 1.), (3., -1.)] {
        // The tool points down its axis, out of the block.
        let p = _input.at([x, 0., up * g / 2.])?.oriented([0., 0., up], [1., 0., 0.])?;
        let ball = p.sphere(5.)?;
        let mill = crate::solid_in::combine(&ball, &p.cylinder(5., 20.)?, Union)?;
        block = crate::solid_in::combine(&block, &mill, Cut)?;
    }
    Ok(block)
}
