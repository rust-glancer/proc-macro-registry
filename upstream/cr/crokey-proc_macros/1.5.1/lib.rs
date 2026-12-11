use crokey::{key, KeyCombination};

pub fn is_interrupt(key: KeyCombination) -> bool {
    matches!(key, key!(ctrl - c))
}

pub fn special() -> [KeyCombination; 2] {
    [key!(backtab), key!(alt - ']')]
}
