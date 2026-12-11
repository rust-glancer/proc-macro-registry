use variant_builder_macro::VariantBuilder;

#[derive(VariantBuilder)]
pub enum Event {
    #[no_builder]
    #[default]
    Ping(u32),
    #[nested_builder]
    Text(String),
}

pub fn build() -> (Event, Event, Event) {
    (Event::default(), Event::ping(7), Event::text(String::new))
}
