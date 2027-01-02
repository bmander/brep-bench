{
    let [a, b, h, d] = dimensions("parallel-ellipse", [5., 3., 10., -1.])?;
    crate::solid_in::ellipse([a, b], _input, [0., h], d)
}
