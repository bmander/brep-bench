{
    let [x, y, h, t] = dimensions("outward-block", [10., 10., 10., 1.])?;
    use mechacad_kernel::ops::{Join, Opening, Sheet};
    let source = _input.block(x, y, h)?;
    crate::solid_in::thicken(
        Sheet::Faces {
            support: &source,
            omit: &[Opening::Top],
        },
        [0., t],
        Join::Sharp,
    )
}
