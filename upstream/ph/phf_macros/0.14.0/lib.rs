#[cfg(test)]
mod tests {
    use phf::{phf_map as map, phf_ordered_map, phf_ordered_set, phf_set};
    use unicase::UniCase;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Kind {
        Default,
        Other,
    }

    const DEFAULT: Kind = Kind::Default;
    const THIRD: u32 = 30;
    const FIRST: u32 = 10;

    static KEYWORDS: phf::Map<&str, Kind> = map! {
        "a" | "A" => DEFAULT,
        "b" => Kind::Other,
    };
    static COUNTS: phf::OrderedMap<u16, u32> = phf_ordered_map! {
        3u16 => THIRD,
        1u16 | 2u16 => FIRST,
    };
    static KEYS: phf::Set<UniCase<&str>> = phf_set! {
        UniCase::ascii("a"),
        UniCase::ascii("B"),
    };
    static ORDERED: phf::OrderedSet<UniCase<&str>> = phf_ordered_set! {
        UniCase::ascii("B"),
        UniCase::ascii("a"),
    };
    static EMPTY_MAP: phf::Map<&str, u32> = map! {};
    static EMPTY_SET: phf::Set<&str> = phf_set! {};

    #[test]
    fn public_collections_keep_keys_values_and_order() {
        assert_eq!(KEYWORDS.get("a"), Some(&Kind::Default));
        assert_eq!(KEYWORDS.get("b"), Some(&Kind::Other));
        assert_eq!(
            COUNTS.entries().map(|(&key, _)| key).collect::<Vec<_>>(),
            [3, 1, 2]
        );
        assert!(KEYS.contains(&UniCase::ascii("b")));
        assert_eq!(ORDERED.iter().next(), Some(&UniCase::ascii("b")));
        assert!(EMPTY_MAP.is_empty());
        assert!(EMPTY_SET.is_empty());
    }
}
