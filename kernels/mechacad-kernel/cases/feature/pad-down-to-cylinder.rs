{
    let [r, s, a, h] = dimensions("pad-contact", [10., 20., 3., 15.])?;
    let frame = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let blank = frame.cylinder_between(r, -s, s)?;
    crate::solid_in::model(blank)?.extrude_to_wall([-a, a], &[[-a, h], [a, h]])
}
