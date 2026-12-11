use std::fmt::{Debug, Display};

use trait_mux::trait_mux;

trait_mux!(
    enum Mux {
        Debug,
        Display,
    }
);
