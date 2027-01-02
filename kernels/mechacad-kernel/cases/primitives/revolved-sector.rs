{
    let [a, b, h] = dimensions("quarter-annulus", [6., 10., 4.])?;
    _input.revolve_rectangle(a, b, h, mechacad_kernel::ops::Turn::Quarter)
}
