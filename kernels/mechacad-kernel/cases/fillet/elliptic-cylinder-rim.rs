{
    let [a, b, h, t] = dimensions("outside-outline-round", [10., 6., 8., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, Guide, Region};
    crate::solid_in::guide(
        _input,
        &Guide::Ellipse([a, b]),
        [0., h],
        Region::Prism,
        Blend::Round { radius: t },
    )
}
