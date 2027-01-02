{
    let [x, y, r, h, t] = dimensions("rim-and-corners", [10., 6., 3., 5., 1.])?;
    use mechacad_kernel::ops::blend::{Region, Run};
    let outline = Run::rounded(&[([-x, -y], r), ([x, -y], r), ([x, y], r), ([-x, y], r)])?;
    crate::solid_in::rim(_input, &outline, [0., h], Region::Prism, [0., t])
}
