use std::fmt;

proofman_macros::trace!(Entry, Log<F> { count: F, row: [F; 2] }, 1, 2, 16);
proofman_macros::values!(Witness<F> { element: F });
