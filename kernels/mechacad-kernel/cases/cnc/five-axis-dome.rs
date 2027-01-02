{
    let [
        r0,
        cutter,
        length,
        angle,
        seat,
        down,
        hole,
        tip,
        point,
        blank,
        height,
        rougher,
    ] = dimensions(
        "radial-cuts",
        [40., 4., 40., 40., 5., 1.5, 2.5, 30., 2.5, 50., 45., 8.],
    )?;
    use mechacad_kernel::ops::{RadialSeats, SphericalFinish};
    let rings = (75..90).map(f64::from).collect::<Vec<_>>();
    let seats = RadialSeats {
        slots: &[7, 22, 37, 52, 67, 82, 97, 112, 127, 142, 157, 172],
        latitude: angle,
        radius: seat,
        floor: r0 - down,
        bore: hole,
        tip,
        point,
        length,
    };
    let program = SphericalFinish {
        radius: r0,
        cutter,
        length,
        meridians: 180,
        start: 3.,
        latitudes: &rings,
    };
    let mut rough = vec![];
    for z in (1..=8).rev().map(|i| r0 * i as f64 / 8. + 1.) {
        let mut level = vec![];
        let mut r = (r0 * r0 - z * z).max(0.).sqrt() + rougher + 1.;
        while r < blank + rougher {
            level.push([r, z, rougher]);
            r += 1.5 * rougher
        }
        rough.extend(level.into_iter().rev());
    }

    let stock = _input.cylinder_between(blank, 0., height)?;
    crate::solid_in::model(stock)?.machine(mechacad_kernel::ops::Toolpath::Radial {
        finish: program,
        rough: &rough,
        seats: Some(seats),
    })
}
