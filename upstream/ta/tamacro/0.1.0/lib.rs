use std::fmt::{self, Write};

use formatter::{Format, Formatter};
use tamacro::{DisplayFromConstSymbol, DisplayFromFormat, FormatFromConstSymbol};

mod formatter {
    use std::fmt;

    pub struct Formatter<'a>(&'a mut String);

    impl<'a> Formatter<'a> {
        pub fn new(out: &'a mut String) -> Self {
            Self(out)
        }
    }

    impl fmt::Write for Formatter<'_> {
        fn write_str(&mut self, value: &str) -> fmt::Result {
            self.0.push_str(value);
            Ok(())
        }
    }

    pub trait Format {
        fn format(&self, formatter: &mut Formatter<'_>) -> fmt::Result;
    }
}

#[derive(DisplayFromFormat, FormatFromConstSymbol)]
pub enum Operator {
    #[symbol = "+"]
    Plus,
}

#[derive(DisplayFromConstSymbol)]
pub enum Marker {
    #[symbol = "*"]
    Star,
}
