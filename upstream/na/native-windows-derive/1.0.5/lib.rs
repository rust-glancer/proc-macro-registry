#![cfg(windows)]
#![allow(dead_code)]

use native_windows_derive::{NwgPartial, NwgUi};
use native_windows_gui::{self as nwg, NativeUi};

#[derive(Default, NwgPartial)]
struct Content {
    #[nwg_control(text: "Ready")]
    label: nwg::Label,
}

#[derive(Default, NwgUi)]
struct Form {
    #[nwg_control(title: "Witness")]
    window: nwg::Window,

    #[nwg_partial(parent: window)]
    content: Content,
}

fn create() -> Result<(), nwg::NwgError> {
    let ui = Form::build_ui(Form::default())?;
    let _window = &ui.window;
    Ok(())
}
