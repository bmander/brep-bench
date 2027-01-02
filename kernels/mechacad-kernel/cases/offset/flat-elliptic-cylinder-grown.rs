{
    let [a, b, h, d] = dimensions("parallel-ellipse", [10., 2., 10., 1.])?;
    crate::solid_in::ellipse([a, b], _input, [0., h], d)
}
