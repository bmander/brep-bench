{
    let [x, y, h, half, low, high, radius] = dimensions("round-over-hole", [40., 30., 20., 4., 2., 10., 6.])?;
    use mechacad_kernel::{Boolean, ops::blend::Blend};
    let block = _input.block(x, y, h)?;
    let hole = _input.block_between([x / 2. - half, low, -1.], [x / 2. + half, high, h + 1.])?;
    let block = crate::solid_in::combine(&block, &hole, Boolean::Cut)?;
    let part = crate::solid_in::model(block)?;
    let edge = crate::pick::corner(&part, ([0., 1., 0.], 0.), ([0., 0., 1.], h));
    part.fillet_edges(edge, Blend::Round { radius })
}
