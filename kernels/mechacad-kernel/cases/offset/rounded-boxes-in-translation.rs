{
    let [d] = dimensions("boxes-moving", [1.5])?;
    use mechacad_kernel::ops::{Join, Motion};
    // The second box slides along its three sides over the first one, which
    // gives all the places of its center. The two growths add up.
    let sides = [([1., 8., -4.], 5.), ([8., 1., 4.], 3.), ([4., -4., -7.], 2.)]
        .map(|(v, l): ([f64; 3], f64)| v.map(|x| x * l / 9.));
    let half = [4., 3., 2.];
    let start: [f64; 3] = std::array::from_fn(|k| -sides.iter().map(|s| s[k]).sum::<f64>() / 2.);
    let block = _input.at(start)?.block_between(half.map(|x| -x), half)?;
    let mut all = block;
    for side in sides {
        all = all.swept(Motion::Translate(side))?;
    }
    all.offset_with(d, Join::Round)
}
