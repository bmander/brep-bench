{
    let [a, b, x, y, z] = parameters("two-balls", [
        ("radius", 5.511), ("other", 3.317), ("x", 4.231), ("y", 3.467), ("z", 2.653),
    ])?;
    let first = _input.sphere(a)?;
    let second = _input.at([x, y, z])?.sphere(b)?;
    crate::solid_in::combine(&first, &second, mechacad_kernel::Boolean::Common)
}
