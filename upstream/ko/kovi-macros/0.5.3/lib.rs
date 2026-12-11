#[kovi::plugin]
async fn register() {}

pub fn build() -> kovi::plugin::Plugin {
    get_plugin()
}
