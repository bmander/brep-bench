{
    let [x, y, h, r] = dimensions("bore-row", [100., 20., 10., 2.])?;
    use mechacad_kernel::{Boolean, ops};
    let mut stock = _input.block(x, y, h)?;
    let cutter = ops::cylinder_between(r, -1., h + 1.)?;
    for i in 1..=9 {
        let tool = _input.locate([x / 10. * f64::from(i), y / 2., 0.], &cutter)?;
        stock = crate::solid_in::combine(&stock, tool, Boolean::Cut)?;
    }
    Ok(stock)
}
