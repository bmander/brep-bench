{
    let [a, b, h, n] = dimensions("twist-square", [15., 5., 40., 0.5])?;
    let end = |r: f64| [[-r, -r], [r, -r], [r, r], [-r, r]];
    _input.twisted_loft(&end(a), &end(b), h, n)
}
