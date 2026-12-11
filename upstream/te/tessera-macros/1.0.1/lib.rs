use tessera_ui::{EntryPoint, entry, lint};

#[lint(allow(tessera::redundant_render_slot))]
pub mod settings {
    pub fn label() -> &'static str {
        "Settings"
    }
}

#[entry]
pub fn run() -> EntryPoint {
    EntryPoint::new(|| {})
}
