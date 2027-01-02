{
    use mechacad_kernel::{Boolean, ops::{Axis, Profile, revolve}};
    let [open] = drawn([("open_port", 1.)])?;
    let [s] = parameters("valve-ports", [("shift", 0.001)])?;
    let w = std::f64::consts::FRAC_PI_3;
    // A window is a rectangle turned about z through 60°.
    let sleeve = |inner: f64, outer: f64, from: f64| {
        let ring = _input.cylinder(outer, 12.)?;
        let bore = _input.cylinder_between(inner, -1., 13.)?;
        let ring = crate::solid_in::combine(&ring, &bore, Boolean::Cut)?;
        let (sin, cos) = from.sin_cos();
        let half = _input.oriented([sin, -cos, 0.], [cos, sin, 0.])?;
        let (a, b) = (inner - 1., outer + 1.);
        let window = Profile::polygon(half, &[[a, 3.], [b, 3.], [b, 9.], [a, 9.]])?;
        let tool = revolve(&window, Axis::Y, w)?;
        crate::solid_in::combine(&ring, &tool, Boolean::Cut)
    };
    let inner = sleeve(8., 11., 0.)?;
    let outer = sleeve(11., 14., w + (1. - 2. * open) * s)?;
    crate::solid_in::combine(&inner, &outer, Boolean::Union)
}
