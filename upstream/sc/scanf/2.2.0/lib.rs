pub fn read() -> std::io::Result<u32> {
    let mut age = 0;
    scanf::scanf!("age={}", &mut age)?;
    Ok(age)
}

pub fn parse(text: &str) -> std::io::Result<(u32, u32)> {
    let mut first = 0;
    scanf::sscanf!(text, "age={}", &mut first)?;
    let second: u32 = scanf::sscanf!(text, "age={}")?;
    Ok((first, second))
}
