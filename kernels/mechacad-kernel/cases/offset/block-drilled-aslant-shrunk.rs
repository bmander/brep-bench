{
    let [x, y, h, lean, r, d] = dimensions("aslant-shrunk", [40., 30., 20., 30., 4., 1.5])?;
    use crate::solid_in::Parallel as _;
    let block = _input.block(x, y, h)?;
    let drill = crate::pick::drill(_input, [x / 2., y / 2., h / 2.], h, [lean, 0.], r)?;
    crate::solid_in::combine(&block, &drill, mechacad_kernel::Boolean::Cut)?
        .parallel(-d, mechacad_kernel::ops::Join::Round)
}
