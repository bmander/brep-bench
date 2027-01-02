{
    let [x, y, t, h, d, p, q, r, b, z] =
        dimensions("post-array", [36., 24., 3., 16., 13., 7., 7., 5., 2., 8.])?;
    let (u, v) = (x - t - p, y - t - q);
    use mechacad_kernel::ops::Profile;
    use mechacad_kernel::ops::relief;
    let f = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let stock = Profile::rectangle(f, [x, y])?;
    let pocket = Profile::rectangle(f, [x - t, y - t])?;
    let posts = [[u, v], [-u, v], [-u, -v], [u, -v]]
        .map(|c| Ok([Profile::disk_at(f, c, r)?, Profile::disk_at(f, c, b)?]))
        .into_iter()
        .collect::<Result<Vec<_>, mechacad_kernel::Refusal>>()?;
    let mut levels = vec![(0, &pocket, -d)];
    for [post, hole] in &posts {
        levels.push((1, post, z - d));
        levels.push((levels.len(), hole, -d));
    }

    let stock = relief(&stock, [-h, 0.], &[])?;
        crate::solid_in::model(stock)?.extrude_regions(&levels)
}
