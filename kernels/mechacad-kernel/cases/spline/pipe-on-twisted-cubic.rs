{
    let [a, b, c, d, e, f, r] = dimensions("spatial-disk", [16., 4., 4., 4., 9., 1., 8.])?;
    // Squared components set the six lengths of a cubic with a
    // quadratic speed. The sign choices set the direction of twist.
    let [i, j, k, l, m, n] = [a, b, c, d, e, f].map(f64::sqrt);
    let start = [a - b, 2. * i * j, 0.];
    let mid = [i * k + j * m, j * k - i * m, i * n - j * l];
    let end = [c + d - e - f, 2. * (l * n - k * m), 2. * (l * m + k * n)];
    let next: [f64; 3] = std::array::from_fn(|axis| start[axis] + mid[axis]);
    let last = std::array::from_fn(|axis| next[axis] + end[axis]);
    _input.sweep_cubic(
        [[0.; 3], start, next, last],
        mechacad_kernel::ops::Section::Disk(r),
    )
}
