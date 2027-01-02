{
    use mechacad_kernel::{Boolean, Operand, Placement, boolean, ops::{Axis, Motion, Profile, Segment, revolve}};
    let [rounded, flat, tilt] = drawn([("rounded", 0.), ("flat", 0.), ("tilt", 0.)])?;
    let [x, y, h, r, span] = parameters("square-end-slot", [
        ("length", 20.), ("width", 10.), ("thickness", 4.), ("radius", 2.), ("span", 8.),
    ])?;
    let plate = _input.block_between([0., -y / 2., 0.], [x, y / 2., h])?;
    let [sin, cos] = crate::pick::degrees(tilt);
    let [from, to] = [-2.5 * r - h / 2., h / 2. + 3.5 * r].map(|z| z / cos);
    let start = [x / 2., from * sin, h / 2. + from * cos];
    // The meridian: distance from the axis, and place along it.
    let half = Placement::IDENTITY.at(start)?.oriented([0., 0., 1.], [0., -1., 0.])?;
    let ends = [rounded == 2., rounded >= 1.];
    let mut edges = vec![];
    let mut at = [0., -span / 2.];
    let mut to_point = |edges: &mut Vec<Segment>, p: [f64; 2]| {
        if p != at {
            edges.push(Segment::line(at, p));
        }
        at = p
    };
    let q = r - flat;
    if ends[0] && q > 0. {
        to_point(&mut edges, [flat, -span / 2.]);
        edges.push(Segment::tangent_arc([[flat, -span / 2.], [r, -span / 2.], [r, q - span / 2.]])?);
        at = [r, q - span / 2.];
    } else {
        edges.push(Segment::line([0., -span / 2.], [r, -span / 2.]));
        at = [r, -span / 2.];
    }
    if ends[1] && q > 0. {
        edges.push(Segment::line(at, [r, span / 2. - q]));
        edges.push(Segment::tangent_arc([[r, span / 2. - q], [r, span / 2.], [flat, span / 2.]])?);
        if flat > 0. {
            edges.push(Segment::line([flat, span / 2.], [0., span / 2.]));
        }
    } else {
        edges.push(Segment::line(at, [r, span / 2.]));
        edges.push(Segment::line([r, span / 2.], [0., span / 2.]));
    }
    edges.push(Segment::line([0., span / 2.], [0., -span / 2.]));
    let drum = revolve(&Profile::new(half, edges)?, Axis::Y, std::f64::consts::TAU)?;
    let push = Motion::Translate([0., sin * (to - from), cos * (to - from)]);
    boolean(&plate, Operand::Swept(&drum, Motion::InStock(&push)), Boolean::Cut)
}
