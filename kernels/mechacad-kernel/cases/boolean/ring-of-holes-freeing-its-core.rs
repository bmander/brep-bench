{
    let [r, h, q, c] = dimensions("freed-core", [30., 5., 10., 16.])?;
    let mut disk = _input.cylinder(r, h)?;
    let drill = mechacad_kernel::ops::cylinder_between(q, -1., h + 1.)?;
    for i in 0..6 {
        let [sin, cos] = crate::pick::degrees(60. * f64::from(i));
        let tool = _input.locate([c * cos, c * sin, 0.], &drill)?;
        disk = crate::solid_in::combine(&disk, tool, mechacad_kernel::Boolean::Cut)?;
    }
    Ok(disk)
}
