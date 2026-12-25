//! #3DBenchy, the original from its designer's CAD file (1385 faces).
//!
//! Refused. A pass is the original itself, within 2e-5 in volume, area, centroid and inertia;
//! anything short of it is wrong. What this runner built before was a likeness (the hull's net,
//! the deck well lofted through its plan, the wheelhouse, roof and box cut from half-spaces,
//! cylinders for the holes): 137 faces, 15565.79 against 15551.00 in volume and 9343.63 against
//! 9432.40 in area. No reading or healing fault lies behind that gap; the likeness simply lacks the
//! original's fillets, frames, wheel, chimney taper and lettering. Rebuilding those 1385 faces
//! (361 B-spline nets, 506 extrusions of free-form curves, the rounds and the lettering) has not
//! been done, so the runner refuses rather than give a solid it knows is not the original.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err("occt-rs builds only a likeness of #3DBenchy (its hull net, deck well, wheelhouse and \
         holes: 137 faces, its volume 0.1% and its area 0.9% off), not the original's 1385 faces \
         with their rounds, frames, wheel and lettering, which a pass needs"
        .into())
}
