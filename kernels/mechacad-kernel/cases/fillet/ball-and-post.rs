{
    let [r, b, h, f] = dimensions("roll-ball", [10., 4., 15., 2.])?;
    use mechacad_kernel::ops::blend::{
        Blend,
        Flank::{Axial, Circular, Line},
    };
    let sides = [
        Circular {
            start: [0., -r],
            center: [0., 0.],
            radius: r,
            ccw: true,
        },
        Axial {
            radius: b,
            upper: true,
        },
        Line([b, h]),
        Line([0., h]),
    ];
    let part = crate::solid_in::model(_input.blend_revolution(&sides, &[])?)?;
    part.fillet_edges(
        mechacad_kernel::ops::blend::EdgeSet::wall_crossings(&part),
        Blend::Round { radius: f },
    )
}
