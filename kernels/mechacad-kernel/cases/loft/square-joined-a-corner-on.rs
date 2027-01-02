{
    // Straight rails, each a quarter turn on, as cubics.
    let [r] = dimensions("corner-on", [10.])?;
    let corners = [[r, -r], [r, r], [-r, r], [-r, -r]];
    let rails: Vec<[[f64; 3]; 4]> = (0..4)
        .map(|i| {
            let ([a, b], [c, d]) = (corners[i], corners[(i + 1) % 4]);
            std::array::from_fn(|k| {
                let t = k as f64 / 3.;
                [a + (c - a) * t, b + (d - b) * t, 2. * r * t]
            })
        })
        .collect();
    _input.loft_guides(&rails)
}
