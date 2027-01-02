{
    let [x, y, h, r, d] = dimensions("bored-through", [200., 200., 40., 30., 30.])?;
    mechacad_kernel::ops::BoredStock {
        frame: _input,
        size: [x, y, h],
        fillet: 0.,
        radius: r,
        depth: None,
    }
    .offset(d)
}
