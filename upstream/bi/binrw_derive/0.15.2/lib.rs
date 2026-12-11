#[cfg(test)]
mod tests {
    use binrw::{
        BinRead, BinResult, BinWrite, Endian, NamedArgs, binread, binrw, binwrite, io::Cursor,
        parser, writer,
    };

    #[derive(BinRead)]
    #[br(big, import(size: u8))]
    struct Imported {
        #[br(count = size)]
        data: Vec<u8>,
    }

    #[derive(BinWrite)]
    #[bw(little)]
    struct WriteOnly(u16);

    #[binread]
    struct ReadTemp {
        #[br(temp)]
        prefix: u8,
        #[br(calc = prefix + 1)]
        length: u8,
    }

    fn marker() -> u8 {
        7
    }

    #[binwrite]
    struct Written {
        #[bw(calc = marker())]
        marker: u8,
        value: u8,
    }

    #[binrw]
    #[brw(big)]
    struct Point(u16, u16);

    #[derive(NamedArgs)]
    struct Required {
        amount: u8,
    }

    #[derive(NamedArgs)]
    struct Defaulted {
        #[named_args(default = marker())]
        amount: u8,
    }

    #[parser(reader: input, endian)]
    fn parse(bias: u8) -> BinResult<u8> {
        Ok(u8::read_options(input, endian, ())? + bias)
    }

    #[writer(writer, endian: order)]
    fn put(value: &u8, bias: u8) -> BinResult<()> {
        (value + bias).write_options(writer, order, ())
    }

    #[test]
    fn generated_read_write_and_builder_interfaces() {
        let imported =
            Imported::read_options(&mut Cursor::new([1_u8, 2, 3]), Endian::Big, (2,)).unwrap();
        assert_eq!(imported.data, [1, 2]);
        assert_eq!(
            ReadTemp::read_options(&mut Cursor::new([5]), Endian::Big, ())
                .unwrap()
                .length,
            6
        );

        let mut output = Cursor::new(Vec::new());
        Written { value: 9 }
            .write_options(&mut output, Endian::Big, ())
            .unwrap();
        assert_eq!(output.into_inner(), [7, 9]);

        let mut output = Cursor::new(Vec::new());
        WriteOnly(0x1234).write(&mut output).unwrap();
        assert_eq!(output.into_inner(), [0x34, 0x12]);

        let point = Point::read(&mut Cursor::new([0, 1, 0, 2])).unwrap();
        assert_eq!((point.0, point.1), (1, 2));
        let mut output = Cursor::new(Vec::new());
        point.write(&mut output).unwrap();
        assert_eq!(output.into_inner(), [0, 1, 0, 2]);

        assert_eq!(Required::builder().amount(6).finalize().amount, 6);
        assert_eq!(Defaulted::builder().finalize().amount, 7);
        assert_eq!(parse(&mut Cursor::new([1]), Endian::Big, (2,)).unwrap(), 3);
        let mut output = Cursor::new(Vec::new());
        put(&4, &mut output, Endian::Big, (5,)).unwrap();
        assert_eq!(output.into_inner(), [9]);
    }
}
