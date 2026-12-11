#![allow(dead_code)]

use tauri as framework;

#[tauri::command(rename_all = "snake_case", rename = "hello", root = "framework")]
fn greet(user_name: String) -> String {
    user_name
}

#[tauri_macros::command(async)]
fn ping() {}

#[cfg(not(target_os = "android"))]
mod mobile {
    #[tauri::mobile_entry_point]
    pub async fn run() {}
}

const ICON: tauri::image::Image<'static> = tauri::include_image!("icons/icon.png");

fn root() -> tauri::Context<tauri::test::MockRuntime> {
    tauri::generate_context!(
        "tauri.conf.json",
        framework,
        assets = tauri::test::noop_assets(),
        test = true,
    )
}

fn builder() -> tauri::Builder<tauri::test::MockRuntime> {
    let _: tauri::ipc::CommandMetadata = tauri::command_metadata!(greet);
    tauri::Builder::new().invoke_handler(tauri::generate_handler![
        #![plugin(witness)]
        greet,
        ping,
    ])
}
