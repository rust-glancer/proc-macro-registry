pub const ERROR: farben::FarbenStr = farben::color!("[bold red]Error");
pub const SUMMARY: farben::FarbenStr = farben::colorb!("[bold]Summary:");

pub fn items(items: &[u32]) -> String {
    farben::cformat!("[yellow]Items: {}", items.len())
}

pub fn item(name: &str) -> String {
    farben::cformatb!("[blue]Item: {name}")
}

#[allow(deprecated)]
pub const IMPORTANT: &str = farben_macros::markdown!("**Important**");
