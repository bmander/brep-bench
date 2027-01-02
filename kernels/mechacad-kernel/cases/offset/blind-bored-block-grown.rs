{
    use crate::solid_in::Parallel as _;
    let [x, y, h, fillet, diameter, depth, d] = parameters(
        "bored",
        [
            ("length", 20.),
            ("width", 20.),
            ("height", 10.),
            ("fillet", 0.),
            ("diameter", 6.),
            ("depth", 8.),
            ("growth", 4.),
        ],
    )?;
    mechacad_kernel::ops::BoredStock {
        frame: _input,
        size: [x, y, h],
        fillet,
        radius: diameter * 0.5,
        depth: Some(depth),
    }
    .parallel(d, mechacad_kernel::ops::Join::Round)
}
