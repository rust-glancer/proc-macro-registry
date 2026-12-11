use manganis::{Asset, AssetOptions, asset as embed, css_module, option_asset};

pub const SITE: Asset = embed!("/assets/site.css", AssetOptions::css().with_minify(true));
pub const OPTIONAL_SITE: Option<Asset> = option_asset!(concat!("/assets/", "unknown.css"));

#[css_module(concat!("/assets/", "site.css"), AssetOptions::css_module())]
pub struct Styles;

pub fn selector() -> String {
    Styles::message.to_string()
}

#[cfg(any(target_os = "ios", target_os = "macos"))]
mod darwin {
    #[manganis::ffi("/src/ios")]
    extern "Swift" {
        pub type Plugin;
        pub fn position(this: &Plugin, accurate: bool) -> Option<String>;
    }

    const _: fn(&Plugin, bool) -> Result<Option<String>, &'static str> = position;
}

#[cfg(target_os = "android")]
mod android {
    #[manganis::ffi("/src/android")]
    extern "Kotlin" {
        pub type Plugin;
        pub fn position(this: &Plugin, accurate: bool) -> Option<String>;
    }

    const _: fn(&Plugin, bool) -> Result<Option<String>, String> = position;
}
