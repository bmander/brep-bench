{
    let [x, y, r] = dimensions("symmetric-disk", [12., 16., 20.])?;
    let e = x.hypot(y);
    _input.sweep_cubic(
        [[0.; 3], [x, -y, 0.], [x + e, -y, 0.], [2. * x + e, 0., 0.]],
        mechacad_kernel::ops::Section::Disk(r),
    )
}
