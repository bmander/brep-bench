{
    let [r, h] = dimensions("ruled-quadric", [5., 5.])?;
    _input.ruled_circles([r, 0., -h], [0., r, h])
}
