use io_enum::{BufRead, Read, Seek, Write};

#[derive(Read, Write, Seek, BufRead)]
pub enum Either<A, B> {
    Left(A),
    Right(B),
}

pub fn process(
    mut data: Either<std::io::Cursor<Vec<u8>>, std::io::Cursor<Vec<u8>>>,
) -> std::io::Result<String> {
    use std::io::{BufRead as _, Seek as _, Write as _};

    data.write_all(b"hello")?;
    data.rewind()?;
    let mut line = String::new();
    data.read_line(&mut line)?;
    Ok(line)
}
