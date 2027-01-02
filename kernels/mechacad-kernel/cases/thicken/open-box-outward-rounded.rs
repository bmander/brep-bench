{
    let [x, y, h, t] = dimensions("outward-round", [10., 10., 10., 1.])?;
    use mechacad_kernel::ops::{Join, Opening, Sheet};
    let stock = _input.block(x, y, h)?;
    crate::solid_in::thicken(
        Sheet::Faces {
            support: &stock,
            omit: &[Opening::Top],
        },
        [0., t],
        Join::Round,
    )
}
