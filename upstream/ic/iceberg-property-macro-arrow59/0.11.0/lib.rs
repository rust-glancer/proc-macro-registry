#[derive(iceberg_property_macro::Properties)]
pub struct Properties {
    #[property(key = "enabled", default = false, getter)]
    enabled: bool,
    #[property(key = "name", default = "", getter)]
    name: String,
}

iceberg_property_macro::properties_view! {
    pub struct PropertyView {
        #[property(key = "enabled", default = false, getter)]
        enabled: bool,
        #[property(key = "name", default = "", getter)]
        name: String,
    }
}
