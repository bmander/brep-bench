{
    let [r, a, b, pitch, q, t, h] = dimensions("flanged-bore", [32., 15., 8., 24., 3., 6., 10.])?;
    use mechacad_kernel::ops::Profile;
    use mechacad_kernel::ops::relief;
    let plate = Profile::disk(_input, r)?;
    let hub = Profile::disk(_input, a)?;
    let bore = Profile::disk(_input, b)?;
    let y = (pitch / 2.) * 3f64.sqrt();
    let bolts = [
        [pitch, 0.],
        [(pitch / 2.), y],
        [-(pitch / 2.), y],
        [-pitch, 0.],
        [-(pitch / 2.), -y],
        [(pitch / 2.), -y],
    ]
    .map(|c| Profile::disk_at(_input, c, q))
    .into_iter()
    .collect::<Result<Vec<_>, _>>()?;
    let mut levels = vec![(0, &hub, t + h), (1, &bore, 0.)];
    levels.extend(bolts.iter().map(|q| (0, q, 0.)));

    let stock = relief(&plate, [0., t], &[])?;
        crate::solid_in::model(stock)?.extrude_regions(&levels)
}
