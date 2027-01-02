{
    use mechacad_kernel::ops::{Course, Profile, Segment, loft_smooth};
    let section = |h: [f64; 3]| {
        let mut top = crate::wall::bspline([
            [-3., 2.],
            [-1.5, 2. + h[0]],
            [0., 2. + h[1]],
            [1.5, 2. + h[2]],
            [3., 2.],
        ]);
        top.reverse();
        let edges = vec![
            Segment::line([-3., 0.], [3., 0.]),
            Segment::line([3., 0.], [3., 2.]),
            Segment::spline(3, top),
            Segment::line([-3., 2.], [-3., 0.]),
        ];
        Ok::<_, mechacad_kernel::Refusal>([Profile::new(_input, edges)?])
    };
    let [low, middle, high] = [section([1.2, 0.3, 0.])?, section([0.3, 1.2, 0.3])?, section([0., 0.3, 1.2])?];
    loft_smooth(&[(0., &low), (2., &middle), (4., &high)], &Course::default())
}
