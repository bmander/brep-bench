{
    use mechacad_kernel::nurbs::Net;
    let mut poles = vec![];
    for i in 0..4 {
        for j in 0..4 {
            poles.push([p[0] * i as f64 / 3., p[1] * j as f64 / 3., p[2 + 4*i + j], 1.]);
        }
    }
    Net { degrees: [3, 3], columns: 4, knots: None, poles }
}
