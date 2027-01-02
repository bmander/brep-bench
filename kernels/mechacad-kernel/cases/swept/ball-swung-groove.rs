{
    let [d, x, y, h, r] = dimensions("swing-channel", [12., 6., 6., 8., 3.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let plate = _input.block_between([-x, -y, -h], [d + x, d + y, 0.])?;

    let tool = Placement::IDENTITY.at([d, 0., 0.])?.sphere(r)?;
    let path = Motion::Rotate {
        origin: [-d, 0., 0.],
        axis: [0., 0., 1.],
        angle: std::f64::consts::FRAC_PI_2,
    };
    boolean(&plate, Operand::Swept(&tool, path), Boolean::Cut)
}
