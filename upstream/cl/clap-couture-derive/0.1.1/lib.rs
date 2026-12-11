#[derive(clap_couture::Couture)]
#[couture(messages = { options = "Flags", usage = usage_label() })]
pub struct Cli {}

fn usage_label() -> &'static str {
    "Usage"
}
