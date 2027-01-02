use mechacad_kernel::{
    Placement, Refusal,
    ops::{Profile, Segment, Uv},
};

/// An L of two arms of one width, all its corners rounded.
pub fn rounded_l(p: Placement, [long, tall, wide, r]: [f64; 4]) -> Result<Profile, Refusal> {
    let at = [
        [0., 0.],
        [long, 0.],
        [long, wide],
        [wide, wide],
        [wide, tall],
        [0., tall],
    ];
    let toward = |a: Uv, b: Uv| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].abs() + d[1].abs();
        [a[0] + r * d[0] / l, a[1] + r * d[1] / l]
    };
    let mut edges = vec![];
    for i in 0..6 {
        let [before, a, b] = [at[(i + 5) % 6], at[i], at[(i + 1) % 6]];
        edges.push(Segment::tangent_arc([toward(a, before), a, toward(a, b)])?);
        edges.push(Segment::line(toward(a, b), toward(b, a)));
    }
    Profile::new(p, edges)
}
