use std::fmt::Write as _;
use std::io::Write as _;

pub fn render(amount: i32) -> String {
    interpol::format!("amount: {amount + 1:02}")
}

pub fn write_string(amount: i32) -> Result<String, std::fmt::Error> {
    let mut output = String::new();
    interpol::write!(&mut output, "{amount}")?;
    Ok(output)
}

pub fn write_bytes(amount: i32) -> Result<Vec<u8>, std::io::Error> {
    let mut output = Vec::new();
    interpol::writeln!(&mut output, "{amount}",)?;
    Ok(output)
}

pub fn show(total: i32) {
    interpol::print!("total {total}");
    interpol::println!("next {total + 1}");
    interpol::eprint!("total {total}");
    interpol::eprintln!("next {total + 1}");
}
