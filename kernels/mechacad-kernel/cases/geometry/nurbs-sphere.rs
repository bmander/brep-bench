{
    let [r] = dimensions("ball", [5.])?;
    // Tensor product of the rational unit circle and two quarter-circle spans.
    _input.revolve_ellipse(r, r)
}
