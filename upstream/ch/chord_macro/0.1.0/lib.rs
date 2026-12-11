use tuie::prelude::{chord, Chord};

pub fn is_quit(value: Chord) -> bool {
    matches!(value, chord!(Ctrl + Char('q')))
}

pub fn previous() -> Chord {
    chord!(Shift + Tab)
}
