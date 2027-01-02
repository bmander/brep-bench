{
    let [major, pitch, start, slope, shank_len, before, after] =
        dimensions("ridge-runout", [4., 1.25, 7.5, 3.125, 7.5, 1.25, 2.5])?;
    let end = start + slope + shank_len;
    use mechacad_kernel::{
        Boolean, Screw,
        ops::{Axis, Profile, revolve},
    };

    let minor = major - 5. * 3f64.sqrt() * pitch / 16.;
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let section = Profile::polygon(
        plane,
        &[
            [0., 0.],
            [major, 0.],
            [major, start],
            [minor, start + slope],
            [minor, end],
            [0., end],
        ],
    )?;
    let shank = revolve(&section, Axis::Y, std::f64::consts::TAU)?;
    let ridge = Screw {
        plane: _input,
        radii: [minor, major],
        widths: [0.75 * pitch, pitch / 8.],
        pitch,
        ends: [start - before, end - after],
    };
    crate::solid_in::general(&shank, ridge, Boolean::Union)
}
