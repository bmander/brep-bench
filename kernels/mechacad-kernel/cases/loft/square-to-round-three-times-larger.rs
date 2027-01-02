{
    let [a, r, h] = dimensions("disk-hull", [60., 45., 90.])?;
    _input.loft_disk([[-a; 2], [a; 2]], [0.; 2], r, [0., h])
}
