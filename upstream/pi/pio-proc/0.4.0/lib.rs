const SIZE: usize = 8;

pub fn programs() -> (pio::Program<8>, pio::Program<32>) {
    let inline = pio::pio_asm!("nop", options(max_program_size = SIZE));
    let file = pio::pio_file!("example.pio", select_program("idle"));
    (inline.program, file.program)
}
