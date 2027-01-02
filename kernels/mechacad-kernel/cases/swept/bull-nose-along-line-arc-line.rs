{
    let [x, y, h, a, b, bend, r, depth, l, f] =
        dimensions("arc-mill", [10., 10., 10., 20., 20., 10., 2., 1.5, 5., 0.5])?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{
            Motion,
            blend::{Blend, Run},
        },
    };
    let stock = _input.block_between([-x, -y, -h], [a + bend + x, b + bend + y, 0.])?;
    let mill = crate::solid_in::blend_ends(Placement::IDENTITY.cylinder_between(r, -depth, l)?,&[mechacad_kernel::ops::Opening::Bottom],Blend::Round { radius: f })?;
    let runs = [
        Run::line([0., 0.]),
        Run::arc([a, 0.], [a, bend]),
        Run::line([a + bend, bend]),
    ];
    boolean(
        &stock,
        Operand::Swept(
            &mill,
            Motion::Traverse {
                runs: &runs,
                end: [a + bend, b + bend],
            },
        ),
        Boolean::Cut,
    )
}
