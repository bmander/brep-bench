{
    let [p, w, base, fin] = dimensions("pin-fins", [4., 2., 4., 10.])?;
    let mut sink = _input.block(15. * p, 10. * p, base + fin)?;
    let mut mill = |low: [f64; 2], high: [f64; 2]| {
        let tool = _input.block_between([low[0], low[1], base], [high[0], high[1], base + fin + 1.])?;
        sink = crate::solid_in::combine(&sink, &tool, mechacad_kernel::Boolean::Cut)?;
        Ok(())
    };
    for i in 0..=15 {
        let x = p * f64::from(i);
        let from = if i == 0 { -1. } else { x - w / 2. };
        let to = if i == 15 { x + 1. } else { x + w / 2. };
        mill([from, -1.], [to, 10. * p + 1.])?;
    }
    for j in 0..=10 {
        let y = p * f64::from(j);
        let from = if j == 0 { -1. } else { y - w / 2. };
        let to = if j == 10 { y + 1. } else { y + w / 2. };
        mill([-1., from], [15. * p + 1., to])?;
    }
    Ok(sink)
}
