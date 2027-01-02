{
    let [h] = dimensions("saddle-parts", [2.])?;
    use mechacad_kernel::{Solid, nurbs::Net, ops::trim_below};
    // z = xy over a wider square.
    let w = 2.;
    let saddle = Net {
        degrees: [1, 1],
        columns: 2,
        knots: None,
        poles: vec![[-w, -w, w * w, 1.], [-w, w, -w * w, 1.], [w, -w, -w * w, 1.], [w, w, w * w, 1.]],
    };
    let mut pieces = vec![];
    // Turned over about x, the part above the saddle is the one below it.
    let over = _input.oriented([0., 0., -1.], [1., 0., 0.])?;
    for frame in [_input, over] {
        let block = frame.block_between([-1., -1., -h], [1., 1., h])?;
        let block = block;
        let below = trim_below(&block, &saddle)?;
        let level = [_input.point([0.; 3])?, _input.vector([0., 0., 1.])];
        pieces.extend(below.split(level[0], level[1])?.into_iter().flatten())
    }
    Solid::try_from(&pieces[..])
}
