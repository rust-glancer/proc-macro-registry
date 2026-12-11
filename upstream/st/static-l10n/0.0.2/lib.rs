static_l10n::main!();

pub fn active() -> &'static str {
    static_l10n::lang!("en");
    static_l10n::l10n!("Ready")
}

pub fn formatted(total: u32) -> String {
    static_l10n::f16n!("Count: {}", total)
}
