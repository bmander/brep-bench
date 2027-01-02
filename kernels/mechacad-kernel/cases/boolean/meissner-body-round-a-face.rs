{
    let [s] = dimensions("meissner", [10.])?;
    crate::stock::meissner(_input, s, [[0, 1], [1, 2], [2, 0]])
}
