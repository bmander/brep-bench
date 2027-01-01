//! What the operation a case tried found, where it declined, for the reply's `declined` (SPEC.md, "A
//! runner"). A case refuses in words; a case whose refusal may be the answer a challenge expects also
//! says here what the kernel's error was, by its kind.
use std::cell::Cell;

thread_local!(static FOUND: Cell<Option<&'static str>> = const { Cell::new(None) });

/// The faces given to the operation do not close into one shell.
pub fn open() {
    FOUND.set(Some("open"));
}

/// What the case said its operation found, if it did.
pub fn found() -> Option<&'static str> {
    FOUND.get()
}
