macro_rules! expand_query {
    (record = $row:path, $source:ident = $sql:expr $(, args = [$($arg:expr),* $(,)?])? $(, checked = $flag:literal)?)
        => unknown reads { ty($row); $($(expr($arg);)*)? };
    ($(scalar = _,)? $source:ident = $sql:expr $(, args = [$($arg:expr),* $(,)?])? $(, checked = $flag:literal)?)
        => unknown reads { $($(expr($arg);)*)? };
}
