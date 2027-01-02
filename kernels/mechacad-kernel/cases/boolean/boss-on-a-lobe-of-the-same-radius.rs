{
    let [m, r, w, f, t, h] = dimensions("lobe-boss", [30., 10., 4., 6., 10., 30.])?;
    use mechacad_kernel::{
        Boolean,
        ops::{Disk, Profile, Strip, extrude},
    };
    let disks = [-m, m].map(|x| Disk {
        center: [x, 0.],
        radius: r,
    });
    let strip = Strip {
        sides: [-w, w],
        radii: [[f; 2]; 2],
    };
    let profile = Profile::tangent_strips(_input, &disks, &[strip])?;
    let plate = extrude(&profile, [0., 0., t])?;
    let boss = _input.cylinder(r, h)?;
    crate::solid_in::combine(
        &plate,
        _input.locate([m, 0., 0.], &boss)?,
        Boolean::Union,
    )
}
