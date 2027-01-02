{
    let [x, y, d, r, h] = [20., 20., 6., 2., 10.];
    let p = _input.in_axes([0., 0., 1.], [1., 0., 0.])?;

    crate::solid_in::corner(p, [[0., 0.], [x, y]], [d, d, 0.], h, r)
}
