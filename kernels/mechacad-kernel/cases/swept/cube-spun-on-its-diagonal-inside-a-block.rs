{
    let [b, r] = dimensions("spun-cube", [3., 1.])?;
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.block_between([-b; 3], [b; 3])?;
    let tool = Placement::IDENTITY.block_between([-r; 3], [r; 3])?;
    let motion = Motion::Rotate {
        origin: [0.; 3],
        axis: [1.; 3],
        angle: std::f64::consts::TAU,
    };
    boolean(&stock, Operand::Swept(&tool, motion), Boolean::Cut)
}
