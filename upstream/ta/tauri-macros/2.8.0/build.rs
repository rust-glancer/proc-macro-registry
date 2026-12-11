fn main() {
    println!("cargo:rustc-env=TAURI_ANDROID_PACKAGE_NAME_PREFIX=org_example");
    println!("cargo:rustc-env=TAURI_ANDROID_PACKAGE_NAME_APP_NAME=witness");
}
