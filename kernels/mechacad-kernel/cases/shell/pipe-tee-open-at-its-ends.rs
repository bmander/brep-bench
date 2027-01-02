{
    use crate::pipes::rod;
    use mechacad_kernel::Boolean;
    let tee = |run: f64, branch: f64, past: f64| {
        let along = rod(_input, 0, [0.; 3], run, [-15. - past, 15. + past])?;
        let up = rod(_input, 2, [0.; 3], branch, [0., 15. + past])?;
        crate::solid_in::combine(&along, &up, Boolean::Union)
    };
    crate::solid_in::combine(&tee(5., 3., 0.)?, &tee(4., 2., 1.)?, Boolean::Cut)
}
