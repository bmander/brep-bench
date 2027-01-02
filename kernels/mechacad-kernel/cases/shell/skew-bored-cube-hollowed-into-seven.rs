{
    use mechacad_kernel::{Boolean, ops::Join};
    let bores = [([0., 2., -2.], 0), ([-2., 0., 2.], 1), ([2., -2., 0.], 2)];
    let stock = crate::pipes::bored(_input, 6., 1., &bores)?;
    let voids = crate::solid_in::model(stock.clone())?.offset_with(-1.75, Join::Sharp)?;
    crate::solid_in::combine(&stock, &voids, Boolean::Cut)
}
