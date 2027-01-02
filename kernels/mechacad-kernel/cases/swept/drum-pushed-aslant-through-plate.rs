{
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::Motion};
    let [x, y, h, tilt, r, lean, span] = parameters("aslant-slot", [
        ("length", 20.), ("width", 10.), ("thickness", 4.), ("tilt", 0.),
        ("radius", 2.), ("lean", 90.), ("span", 8.),
    ])?;
    let plate = _input.block_between([0., -y / 2., 0.], [x, y / 2., h])?;
    let ([s, c], [sin, cos]) = (crate::pick::degrees(lean), crate::pick::degrees(tilt));
    let way = [c, s * sin, s * cos];
    // From 2.5 radii below the plate to 3.5 radii above it.
    let [from, to] = [-2.5 * r - h / 2., h / 2. + 3.5 * r].map(|z| z / way[2]);
    let start = [x / 2. + from * way[0], from * way[1], h / 2. + from * way[2]];
    let drum = Placement::IDENTITY.at(start)?.oriented([1., 0., 0.], [0., 1., 0.])?;
    let drum = drum.cylinder_between(r, -span / 2., span / 2.)?;
    let push = Motion::Translate(way.map(|v| v * (to - from)));
    boolean(&plate, Operand::Swept(&drum, Motion::InStock(&push)), Boolean::Cut)
}
