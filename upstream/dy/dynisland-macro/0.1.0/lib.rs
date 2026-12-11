use dynisland_macro::{MultiWidgetConfig, OptDeserializeConfig};

#[derive(Debug, Clone, Default, serde::Serialize, MultiWidgetConfig, OptDeserializeConfig)]
pub struct Widget {
    pub size: u32,
    #[child_only]
    pub command: String,
}

pub fn configuration() -> Widget {
    DeWidgetMain::default()
        .into_main_config()
        .get_for_window("main", 0)
}
