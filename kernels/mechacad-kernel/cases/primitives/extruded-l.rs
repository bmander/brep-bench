{
    let [x, y, t, w, h] = dimensions("l-plate", [20., 15., 5., 5., 8.])?;
    _input.extrude(&[[0., 0.], [x, 0.], [x, t], [w, t], [w, y], [0., y]], h)
}
