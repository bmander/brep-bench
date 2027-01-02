{
    let [x, y, first, r, b, h, f] = dimensions("step-rim", [80., 40., 30., 5., 10., 10., 2.])?;
    let c = first + r + b;
    use mechacad_kernel::ops::blend::{Region, Run};
    let outline = vec![
        Run::line([r, 0.]),
        Run::arc([first, 0.], [first, -r]),
        Run::arc([c - b, -r], [c, -r]),
        Run::arc([c, -r - b], [c, -r]),
        Run::line([c + b, -r]),
        Run::arc([c + b, 0.], [c + b + r, 0.]),
        Run::line([c + b + r, r]),
        Run::arc([x - r, r], [x - r, 2. * r]),
        Run::line([x, 2. * r]),
        Run::arc([x, y - r], [x - r, y - r]),
        Run::line([x - r, y]),
        Run::arc([r, y], [r, y - r]),
        Run::line([0., y - r]),
        Run::arc([0., r], [r, r]),
    ];
    crate::solid_in::rim(_input, &outline, [0., h], Region::Prism, [0., f])
}
