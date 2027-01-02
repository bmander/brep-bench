{
    let [r, z] = dimensions("ball-cap", [10., -5.])?;
    // One rational quadratic spanning 120 degrees, from z = -5 to the pole.
    _input.revolve_circle_arc(r, z)
}
