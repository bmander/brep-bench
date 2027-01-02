{
    let [n] = drawn([("count", 6.)])?;
    let [r, h, c, q] = parameters("index-count", [
        ("radius", 20.), ("thickness", 5.), ("circle", 12.), ("hole", 2.),
    ])?;
    let mut disk = _input.cylinder_between(r, -h, 0.)?;
    let drill = mechacad_kernel::ops::cylinder_between(q, -h - 1., 1.)?;
    for i in 0..n as usize {
        let [sin, cos] = crate::pick::degrees(360. * i as f64 / n);
        let tool = _input.locate([c * cos, c * sin, 0.], &drill)?;
        disk = crate::solid_in::combine(&disk, tool, mechacad_kernel::Boolean::Cut)?;
    }
    Ok(disk)
}
