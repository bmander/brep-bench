{
    use crate::solid_in::Parallel as _;
    let [x, y, h, fillet, shrink, diameter, depth] = parameters("bored-shrunk", [
        ("length", 20.), ("width", 20.), ("height", 10.), ("fillet", 0.),
        ("shrink", 1.), ("diameter", 6.), ("depth", 7.),
    ])?;
    mechacad_kernel::ops::BoredStock {
        frame: _input,
        size: [x, y, h],
        fillet,
        radius: diameter * 0.5,
        depth: Some(depth),
    }
    .parallel(-shrink, mechacad_kernel::ops::Join::Round)
}
