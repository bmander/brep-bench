{
    let [x, y, u, r, h] = dimensions("bored-ear", [80., 40., 20., 8., 10.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let f = _input
        .at([0., h / 2., 0.])?
        .in_axes([1., 0., 0.], [0., 0., 1.])?;
    let plate = Profile::polygon(f, &[[0., 0.], [x, 0.], [x, y], [0., y]])?;
    let hole = Profile::disk_at(f, [x - u, y / 2.], r)?;
    let stock = sweep(&plate, &[], Path::Line { length: h })?;
        crate::solid_in::model(stock)?.extrude_regions(&[(0, &hole, 0.)])
}
