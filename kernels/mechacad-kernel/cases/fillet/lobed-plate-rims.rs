{
    let [a, r, b, h, f] = dimensions("scalloped-rims", [40., 8., 30., 12., 1.])?;
    use mechacad_kernel::ops::blend::{Carrier::*, Region, Run};
    let mut edges = vec![];
    for k in 0..6 {
        let (s, c) = (k as f64 * std::f64::consts::PI / 3.).sin_cos();
        edges.push(Circle([a * c, a * s], r));
        edges.push(Join(-b));
    }
    let plan = Run::tangent(&edges)?;
    crate::solid_in::rim(_input, &plan, [0., h], Region::Prism, [f, f])
}
