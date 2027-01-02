{
    let [r, z] = dimensions("spheroid", [6., 10.])?;
    // Revolve both quadratic spans of the ellipse, with a double knot at 1/2.
    _input.revolve_ellipse(r, z)
}
