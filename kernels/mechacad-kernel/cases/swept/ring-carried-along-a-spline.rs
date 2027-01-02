{
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let stock = _input.block_between([-6., -6., -8.], [36., 26., 0.])?;
    let wheel = Placement::new([0., 0., 0.5], [0., 1., 0.], [1., 0., 0.])?.torus(1.5, 0.5)?;
    let path = Motion::FollowCubic([[0., 0.], [10., 0.], [20., 20.], [30., 20.]]);
    crate::because(
        "along a cubic that it turns with (Motion::FollowCubic) the kernel carries a box or a \
         rounded mill; this tool is a ring",
        boolean(&stock, Operand::Swept(&wheel, path), Boolean::Cut),
    )
}
