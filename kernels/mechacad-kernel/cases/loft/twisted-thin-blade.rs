{
    let [a, b, h, n] = [20., 0.2, 60., 1.];
    let blade = [[-a, -b], [a, -b], [a, b], [-a, b]];
    _input.twisted_loft(&blade, &blade, h, n)
}
