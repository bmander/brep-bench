{
    let [x, y, low, high, lean, r] = dimensions("stepped-bore", [40., 30., 10., 20., 30., 5.])?;
    use mechacad_kernel::{Boolean, ops::{Profile, extrude}};
    let side = _input.oriented([0., -1., 0.], [1., 0., 0.])?;
    let outline = Profile::polygon(side, &[[0., 0.], [x, 0.], [x, low], [x / 2., low], [x / 2., high], [0., high]])?;
    let block = extrude(&outline, [0., 0., -y])?;
    let drill = crate::pick::drill(_input, [x / 2., y / 2., 0.7 * high], 1.4 * high, [lean, 0.], r)?;
    crate::solid_in::combine(&block, &drill, Boolean::Cut)
}
