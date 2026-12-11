use macron_input::input;

pub fn collect(number: u32) -> impl Iterator<Item = std::io::Result<String>> {
    input!("Item {number}: ")
}
