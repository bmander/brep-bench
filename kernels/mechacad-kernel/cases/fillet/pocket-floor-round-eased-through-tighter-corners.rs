{
    let [x, y, h, d, a, r, b] = dimensions("pocket-floor", [40., 40., 16., 10., 25., 4., 6.])?;
    use mechacad_kernel::ops::blend::{Region, Run};
    let plan = Run::rounded(&[([-a, -a], r), ([a, -a], r), ([a, a], r), ([-a, a], r)])?;
    let mut runs = vec![];
    let mut radii = vec![];
    for (i, &q) in plan.iter().enumerate() {
        runs.push(q);
        radii.push(r);
        if q.center.is_none() {
            let next = plan[(i + 1) % plan.len()].start;
            runs.push(Run::line(std::array::from_fn(|j| {
                (q.start[j] + next[j]) * 0.5
            })));
            radii.push(b)
        }
    }

    crate::solid_in::lower(
        _input,
        &runs,
        [h - d, h],
        Region::Pocket {
            low: [-x, -y],
            high: [x, y],
            floor: 0.,
        },
        &radii,
    )
}
