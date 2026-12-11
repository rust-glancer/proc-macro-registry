use std::io::Write;

pub fn render(value: u32) -> std::io::Result<(&'static str, String, Vec<u8>)> {
    let mut bytes = Vec::new();

    comat::cwrite!(bytes, "{} {name:blue}", value, name = value)?;
    comat::cwriteln!(bytes, "{red}{}{reset}", value)?;
    comat::cprint!("{blue}{}{reset}", value);
    comat::cprintln!("{green}{}{reset}", value);
    println!("{}", comat::cformat_args!("{green}{}{reset}", value));

    Ok((
        comat::comat!("{red}sample{reset}"),
        comat::cformat!("{} {name:red}", value, name = value),
        bytes,
    ))
}

pub fn report_invalid(value: u32) -> ! {
    comat::cpanic!("unknown {red}{}{reset}", value)
}
