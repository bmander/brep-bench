{
    let [u, v, h] = dimensions("l-aslant", [5., 9., 12.])?;
    use mechacad_kernel::ops::{Profile, extrude};
    let outline = Profile::polygon(_input, &[[0., 0.], [24., 0.], [24., 8.], [6., 8.], [6., 20.], [0., 20.]])?;
    let window = Profile::polygon(_input, &[[12., 2.], [20., 2.], [20., 6.], [12., 6.]])?;
    let whole = extrude(&outline, [u, v, h])?;
    mechacad_kernel::boolean(&whole, &extrude(&window, [u, v, h])?, mechacad_kernel::Boolean::Cut)
}
