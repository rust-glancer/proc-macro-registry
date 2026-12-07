macro_rules! instrument {
    attr(skip($($p:ident),* $(,)?) $(, $($rest:tt)*)?) ($function:item) => { $function }
        reads { $(parameter($p);)* };
    attr($($args:tt)*) ($function:item) => { $function };
}
