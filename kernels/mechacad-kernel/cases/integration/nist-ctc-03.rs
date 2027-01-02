{
    // Dimensions from NIST MBE PMI CTC-03, public domain.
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
        [
            25.4, 19.05, 7.9375, 7.9375, 7.9375, 7.9375, 9.525, 13.5255, 16.764, 2.38125,
        ],
    )?;
    enclosure(
        Enclosure {
            plan: [-241.3, 0., 59.98972, 425.45508, 485.4448],
            web: [0., 1.90754, 6.35, 8.89, 58.08726, 57.27954],
            back: 426.38726,
            holes: [
                ([-151.9174, 356.9208], bore1),
                ([-63.0174, 331.5208], bore2),
                ([-38.1, 96.774], bore3),
                ([-38.1, 141.224], bore4),
                ([-38.1, 185.674], bore5),
                ([-38.1, 230.124], bore6),
            ],
            slots: [-190.0174, -126.5174],
            run: ([122.0724, 210.9724], bore7),
            lip: [25.4, 12.7, 103.50754, 128.90754],
            recess: [
                102.38486, 117.62486, 181.12486, 308.12486, 371.62486, 386.86486, 100.96754,
            ],
            mount: 113.56594,
            near: 43.47972,
            far: 440.9948,
            feet: [12.7, -184.15, -57.15, 25.4, 31.75, 19.05, 5.5626],
            rounded: 1,
            left: -222.25,
            right: -19.05,
            flange: [14.60754, 113.56594, 181.12486, 308.12486, 48.514, 12.7],
            port: [30.734, 244.62486],
            port_radius,
            pattern: [225.57486, 263.67486],
            inset,
            bolt,
            assembly: _input,
        },
        )
}
