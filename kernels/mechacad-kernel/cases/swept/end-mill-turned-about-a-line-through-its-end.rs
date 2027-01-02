{
    let [x, y, h, d, r, depth, l, span] =
        dimensions("swing-pocket", [10., 10., 5., 1.5, 3., 2., 4., 120.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let plate = _input.block_between([-x, -y, -h], [x, y, 0.])?;

    let tool = Placement::IDENTITY
        .at([d, 0., 0.])?
        .cylinder_between(r, -depth, l)?;
    let path = Motion::Rotate {
        origin: [-d, 0., 0.],
        axis: [0., 0., 1.],
        angle: span.to_radians(),
    };
    boolean(&plate, Operand::Swept(&tool, path), Boolean::Cut)
}
