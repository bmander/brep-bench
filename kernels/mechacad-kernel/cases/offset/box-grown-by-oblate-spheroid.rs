{
    let [a, b, c, r, k] = dimensions("box-and-spheroid", [6., 4., 2.5, 3., 1.5])?;
    // Stretched along z the spheroid is a ball.
    let axis = _input.vector([0., 0., 1.]);
    let far = {
        let o = _input.point([0.; 3])?;
        (0..3).map(|i| axis[i] * o[i]).sum::<f64>()
    };
    // A map of the world, about the plane z = 0 of the input.
    let stretched = |k: f64| -> [[f64; 4]; 3] {
        let by = |i: usize| (k - 1.) * axis[i];
        std::array::from_fn(|i| {
            std::array::from_fn(|j| match j {
                3 => -far * by(i),
                _ => f64::from(u8::from(i == j)) + by(i) * axis[j],
            })
        })
    };
    let half = [a, b, c];
    let block = _input.block_between(half.map(|x| -x), half)?;
    block.scaled(stretched(k))?.offset(r)?.scaled(stretched(1. / k))
}
