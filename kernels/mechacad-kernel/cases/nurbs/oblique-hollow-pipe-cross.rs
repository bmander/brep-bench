{
    use mechacad_kernel::{Boolean::{Cut, Union}, ops::{Profile, Segment, extrude}};
    let [angle, seam] = parameters("oblique-cross", [("angle", 37.), ("seam", 0.)])?;
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let at = |k: usize, r: f64| {
        let [s, c] = crate::pick::degrees(seam + 45. * k as f64);
        [r * c, r * s]
    };
    // Four quarter spans, each with its middle pole where the tangents meet.
    let circle = (0..4)
        .map(|k| Segment::conic([at(2 * k, 6.), at(2 * k + 1, 6. / half), at((2 * k + 2) % 8, 6.)], half))
        .collect();
    let first = extrude(&Profile::new(_input.at([0., 0., -30.])?, circle)?, [0., 0., 60.])?;
    let [s, c] = crate::pick::degrees(angle);
    let second = _input.oriented([s, 0., c], [0., 1., 0.])?;
    let cross = mechacad_kernel::boolean(&first, &second.cylinder_between(6., -30., 30.)?, Union)?;
    let cross = mechacad_kernel::boolean(&cross, &_input.cylinder_between(4., -31., 31.)?, Cut)?;
    mechacad_kernel::boolean(&cross, &second.cylinder_between(4., -31., 31.)?, Cut)
}
