{
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Motion, Opening, blend::Blend},
    };
    let stock = _input.block_between([-10., -10., -8.], [30., 25., 0.])?;
    let bar = Placement::IDENTITY.cylinder_between(2., -1.5, 5.)?;
    let tool = crate::solid_in::blend_ends(bar, &[Opening::Bottom], Blend::Round { radius: 0.5 })?;
    let path = Motion::Cubic([[0., 0.], [30., 20.], [-10., 20.], [20., 0.]]);
    crate::because(
        "the kernel carries nothing but a ball along a cubic without turning it (Motion::Cubic); \
         this tool is a mill with a rounded corner",
        boolean(&stock, Operand::Swept(&tool, path), Boolean::Cut),
    )
}
