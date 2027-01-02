{
    let [side, r] = dimensions("drill-grid", [30., 2.5])?;
    use mechacad_kernel::Boolean;
    let mut stock = _input.block_between([0.; 3], [side; 3])?;
    let stations = [side / 4., side / 2., 3. * side / 4.];
    let tool = _input.cylinder_between(r, -1., side + 1.)?;
    for x in stations {
        for y in stations {
            stock = crate::solid_in::combine(
                &stock,
                _input.locate([x, y, 0.], &tool)?,
                Boolean::Cut,
            )?;
        }
    }
    for y in stations {
        let axis = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
        stock = crate::solid_in::combine(
            &stock,
            axis.locate([y, side / 2., 0.], &tool)?,
            Boolean::Cut,
        )?;
    }
    for x in stations {
        let axis = _input.in_axes([0., 0., 1.], [1., 0., 0.])?;
        stock = crate::solid_in::combine(
            &stock,
            axis.locate([side / 2., x, 0.], &tool)?,
            Boolean::Cut,
        )?;
    }
    Ok(stock)
}
