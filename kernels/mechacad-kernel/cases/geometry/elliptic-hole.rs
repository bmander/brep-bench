{
    let [x, y, h, a, b] = dimensions("elliptic-hole", [12., 8., 8., 6., 3.])?;
    use mechacad_kernel::{Boolean, boolean};
    let block = _input.block_between([-x, -y, 0.], [x, y, h])?;
    let cutter = _input.elliptic_cylinder([a, b], [-1., h + 1.])?;
    boolean(&block, &cutter, Boolean::Cut)
}
