{
    // Dimensions from the Aetheris metric CTC-03 reference STEP in the public suite.
    use crate::stock::{Enclosure, enclosure};
    let [
        bore1,
        bore2,
        bore3,
        bore4,
        bore5,
        bore6,
        bore7,
        port_radius,
        inset,
        bolt,
    ] = dimensions(
        "enclosure-holes",
        [25.5, 19., 8., 8., 8., 8., 10., 13.5, 17., 2.5],
    )?;
    enclosure(
        Enclosure {
            plan: [-241.3, -1.3, 58., 428., 486.],
            web: [0.2, 2., 6., 9., 58., 57.7],
            back: 428.,
            holes: [
                ([-151.3, 358.], bore1),
                ([-61.3, 333.], bore2),
                ([-39.3, 95.5], bore3),
                ([-39.3, 140.5], bore4),
                ([-39.3, 185.5], bore5),
                ([-39.3, 230.5], bore6),
            ],
            slots: [-188.8, -123.8],
            run: ([123., 213.], bore7),
            lip: [25., 12.5, 103.7, 129.2],
            recess: [101.5, 116.5, 180.5, 305.5, 369.5, 384.5, 101.2],
            mount: 113.2,
            near: 44.,
            far: 442.,
            feet: [12.5, -184.3, -58.3, 25., 32., 19., 5.5],
            rounded: 0,
            left: -221.3,
            right: -21.3,
            flange: [12.7, 113.2, 180.5, 305.5, 49., 12.5],
            port: [31., 243.],
            port_radius,
            pattern: [224., 262.],
            inset,
            bolt,
            assembly: _input.at([0., 0.08726, 0.])?,
        },
        )
}
