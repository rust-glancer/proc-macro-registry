use jl_UI::{ToMacroquadConfig, WindowConfig, jlui_init};

fn config() -> WindowConfig {
    WindowConfig {
        window_title: String::from("Witness"),
        window_width: 800,
        window_height: 600,
        high_dpi: false,
        fullscreen: false,
        sample_count: 1,
        window_resizable: true,
        icon: None,
        platform: Default::default(),
    }
}

#[jlui_init(config)]
pub async fn main() {
    let _ = 0;
}
