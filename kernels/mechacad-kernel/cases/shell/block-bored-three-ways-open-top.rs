{
    use crate::pipes::{bored, shelled};
    let middle = [0.; 3];
    let stock = bored(_input, 5., 2., &[(middle, 0), (middle, 1), (middle, 2)])?;
    shelled(stock, 1., &[[0., 0., 1.]])
}
