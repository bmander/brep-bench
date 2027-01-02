{
    let [r, flat, h, wall, back, floor] = dimensions("d-cup", [20., 12., 30., 3., 4., 5.])?;
    use mechacad_kernel::Boolean::Cut;
    // A cylinder about z cut flat on the side of -x.
    let d = |r: f64, back: f64, [low, high]: [f64; 2]| {
        let side = _input.block_between([-r - 1., -r - 1., low - 1.], [back, r + 1., high + 1.])?;
        crate::solid_in::combine(&_input.cylinder_between(r, low, high)?, &side, Cut)
    };
    let cavity = d(r - wall, -flat + back, [floor, h + 1.])?;
    crate::solid_in::combine(&d(r, -flat, [0., h])?, &cavity, Cut)
}
